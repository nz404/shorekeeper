use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sk_ai::client::{AIService, ChatMessage};
use sk_ai::persona::shorekeeper_prompt;
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use tokio::sync::RwLock;
use tracing::error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingFix {
    pub alias: String,
    pub issue: String,
    pub commands: Vec<String>,
    pub analysis: String,
    pub created_at: DateTime<Utc>,
}

pub type PendingFixStore = Arc<RwLock<HashMap<String, PendingFix>>>;

pub fn create_fix_store() -> PendingFixStore {
    Arc::new(RwLock::new(HashMap::new()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedIssue {
    pub issue_type: String, // "service_down", "disk_full", "high_cpu", "high_ram", "container_crash", "network_issue"
    pub severity: String,   // "warning", "critical"
    pub alias: String,
    pub detail: String,
    pub cpu: Option<f64>,
    pub ram: Option<i64>,
    pub disk: Option<i32>,
}

/// Nama service/container hanya boleh karakter aman; nilai berasal dari teks bebas (pesan error,
/// alias) dan dieksekusi di shell remote, jadi tanpa validasi ini bisa jadi command injection.
fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '@'))
}

/// Cegah spam: jangan buat fix baru jika fix identik (alias + perintah sama) masih menunggu
/// persetujuan dan dibuat kurang dari 30 menit lalu.
const FIX_COOLDOWN_MINUTES: i64 = 30;

pub fn get_fix_commands(issue_type: &str, detail: &str) -> Vec<String> {
    match issue_type {
        "service_down" => {
            let re = regex::Regex::new(r"(?i)service[:\s]+(\S+)").unwrap();
            let service = re.captures(detail)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str())
                .filter(|s| is_safe_name(s))
                .unwrap_or("nginx");
            vec![
                format!("sudo systemctl restart {}", service),
                format!("sudo systemctl status {} --no-pager -l", service),
            ]
        }
        "disk_full" => vec![
            "sudo journalctl --vacuum-size=100M".to_string(),
            r#"sudo find /var/log -name "*.log" -mtime +7 -delete 2>/dev/null || true"#.to_string(),
            r#"sudo find /tmp -mtime +3 -delete 2>/dev/null || true"#.to_string(),
            "df -h /".to_string(),
        ],
        "high_cpu" => vec![
            "ps aux --sort=-%cpu | head -10".to_string(),
            "sudo systemctl status --no-pager -l | grep -i fail".to_string(),
            "uptime".to_string(),
        ],
        "high_ram" => vec![
            "ps aux --sort=-%mem | head -10".to_string(),
            "free -h".to_string(),
            "sudo systemctl status --no-pager -l | grep -i fail".to_string(),
        ],
        "container_crash" => {
            let re = regex::Regex::new(r"(?i)container[:\s]+(\S+)").unwrap();
            if let Some(caps) = re.captures(detail) {
                let container = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                if !is_safe_name(container) {
                    return vec![];
                }
                vec![
                    format!("docker restart {}", container),
                    "sleep 3".to_string(),
                    format!("docker inspect --format='{{{{.State.Status}}}}' {}", container),
                    format!("docker logs {} --tail 20", container),
                ]
            } else {
                vec![
                    r#"docker ps --filter status=exited --format "table {{.Names}}\t{{.Status}}""#.to_string(),
                    r#"docker ps -a --format "{{.Names}}" | xargs -I{} sh -c 'docker inspect --format="{{.Name}} {{.State.Status}}" {}'"#.to_string(),
                ]
            }
        }
        "network_issue" => vec![
            "ping -c 4 8.8.8.8".to_string(),
            "ip route show".to_string(),
            "sudo systemctl status networking --no-pager -l".to_string(),
            r#"sudo systemctl status NetworkManager --no-pager -l 2>/dev/null || echo "NetworkManager not found""#.to_string(),
        ],
        _ => vec![],
    }
}

pub async fn analyze_issue(
    ai: &AIService,
    pool: &MySqlPool,
    admin_name: &str,
    issue: &DetectedIssue,
) -> String {
    let metrics_line = if issue.cpu.is_some() || issue.ram.is_some() || issue.disk.is_some() {
        format!(
            "Metrics: CPU {}%, RAM {}%, Disk {}%",
            issue.cpu.unwrap_or(0.0),
            issue.ram.unwrap_or(0),
            issue.disk.unwrap_or(0)
        )
    } else {
        String::new()
    };

    let user_prompt = format!(
        "SK mendeteksi masalah pada server {}:\nTipe: {}\nDetail: {}\n{}\n\nJelaskan masalah ini kepada Kak {} secara singkat dan padat.\nSebutkan kemungkinan penyebab dan apa yang akan SK lakukan untuk memperbaikinya.\nJangan gunakan Markdown.",
        issue.alias, issue.issue_type, issue.detail, metrics_line, admin_name
    );

    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: shorekeeper_prompt(admin_name),
        },
        ChatMessage {
            role: "user".to_string(),
            content: user_prompt,
        },
    ];

    match ai.chat_completion(pool, &messages, 300).await {
        Ok(res) if !res.trim().is_empty() => res.trim().to_string(),
        _ => format!(
            "Terdeteksi {} pada server {}. Detail: {}",
            issue.issue_type, issue.alias, issue.detail
        ),
    }
}

pub async fn create_pending_fix(
    bot: &Bot,
    chat_id: i64,
    issue: DetectedIssue,
    store: &PendingFixStore,
    ai: &AIService,
    pool: &MySqlPool,
    admin_name: &str,
) {
    let commands = get_fix_commands(&issue.issue_type, &issue.detail);
    if commands.is_empty() {
        return;
    }

    {
        let r = store.read().await;
        let now = Utc::now();
        let duplicate = r.values().any(|f| {
            f.alias == issue.alias
                && f.commands == commands
                && (now - f.created_at).num_minutes() < FIX_COOLDOWN_MINUTES
        });
        if duplicate {
            return;
        }
    }

    // Buang fix kadaluarsa agar store tidak tumbuh tanpa batas.
    {
        let mut w = store.write().await;
        let now = Utc::now();
        w.retain(|_, f| (now - f.created_at).num_hours() < 24);
    }

    let analysis = analyze_issue(ai, pool, admin_name, &issue).await;
    let fix_id = format!(
        "fix_{}_{}",
        Utc::now().timestamp_millis(),
        &uuid::Uuid::new_v4().to_string()[..4]
    );

    {
        let mut w = store.write().await;
        w.insert(
            fix_id.clone(),
            PendingFix {
                alias: issue.alias.clone(),
                issue: issue.detail.clone(),
                commands: commands.clone(),
                analysis: analysis.clone(),
                created_at: Utc::now(),
            },
        );
    }

    let severity_label = if issue.severity == "critical" {
        "CRITICAL"
    } else {
        "WARNING"
    };
    let cmd_preview = commands
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let extra_lines = if commands.len() > 3 {
        format!("\n...dan {} perintah lainnya", commands.len() - 3)
    } else {
        String::new()
    };

    // Teks polos: analisis dari AI dan perintah shell penuh karakter spesial Markdown
    // (_ * ` . - ( ) dll) sehingga parse_mode apa pun rawan ditolak Telegram.
    let msg = format!(
        "{}: Deteksi Masalah — {}\n\n{}\n\nRencana perbaikan:\n{}{}\n\nIzinkan SK mengeksekusi perbaikan ini?",
        severity_label, issue.alias, analysis, cmd_preview, extra_lines
    );

    let keyboard = InlineKeyboardMarkup::default().append_row(vec![
        InlineKeyboardButton::callback("Confirm", format!("autofix_approve_{}", fix_id)),
        InlineKeyboardButton::callback("Cancel", format!("autofix_reject_{}", fix_id)),
    ]);

    if let Err(e) = bot
        .send_message(teloxide::types::ChatId(chat_id), msg)
        .reply_markup(keyboard)
        .await
    {
        error!("Failed to send pending fix to telegram: {}", e);
    }
}
