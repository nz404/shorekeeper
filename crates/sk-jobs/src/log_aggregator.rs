use sk_ai::client::{AIService, ChatMessage};
use sk_ai::persona::shorekeeper_prompt;
use sk_db::models::ServerAlias;
use sk_infra::ssh::{SSHService, SshConfig};
use sqlx::MySqlPool;

const LOG_SOURCES: &[(&str, &str)] = &[
    ("Syslog", "tail -n 50 /var/log/syslog 2>/dev/null | grep -iE \"error|warn|fail|crit\" | tail -20"),
    ("Nginx Error", "tail -n 30 /var/log/nginx/error.log 2>/dev/null | tail -20"),
    ("MySQL Error", "tail -n 30 /var/log/mysql/error.log 2>/dev/null || tail -n 30 /var/log/mariadb/mariadb.log 2>/dev/null | grep -iE \"error|warn\" | tail -20"),
    ("Systemd Journal", "journalctl -p err..crit --since \"24 hours ago\" --no-pager -n 20 2>/dev/null"),
    ("Docker Logs", "docker ps -q 2>/dev/null | head -5 | xargs -I{} docker logs --tail 10 --since 24h {} 2>/dev/null | grep -iE \"error|warn|fail\" | tail -20"),
];

#[derive(Debug, Clone)]
pub struct LogItem {
    pub name: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ServerLog {
    pub alias: String,
    pub logs: Vec<LogItem>,
    pub error: Option<String>,
}

pub async fn collect_server_logs(ssh: &SSHService, server: &ServerAlias) -> ServerLog {
    let cfg = SshConfig::from_server_alias(server, Some(15_000));

    let mut logs = Vec::new();
    // Jika SEMUA perintah gagal, server tidak terjangkau. Sebelumnya `error` selalu None sehingga
    // server mati dilaporkan "tidak ada log error" (seolah bersih).
    let mut reachable = false;
    for (name, cmd) in LOG_SOURCES {
        if let Ok(content) = ssh.run_raw_ssh(&cfg, cmd, 15_000).await {
            reachable = true;
            let trimmed = content.trim();
            if trimmed.len() > 10 {
                let slice = sk_config::truncate_utf8(trimmed, 1000);
                logs.push(LogItem {
                    name: name.to_string(),
                    content: slice.to_string(),
                });
            }
        }
    }

    ServerLog {
        alias: server.alias.clone(),
        logs,
        error: if reachable {
            None
        } else {
            Some("Server tidak dapat dihubungi".to_string())
        },
    }
}

pub async fn analyze_logs_with_ai(
    ai: &AIService,
    pool: &MySqlPool,
    admin_name: &str,
    server_logs: &[ServerLog],
) -> String {
    let raw_content = server_logs
        .iter()
        .map(|s| {
            if s.error.is_some() {
                format!("Server {}: Tidak dapat dihubungi", s.alias)
            } else if s.logs.is_empty() {
                format!("Server {}: Tidak ada log error/warning ditemukan", s.alias)
            } else {
                let log_str = s
                    .logs
                    .iter()
                    .map(|l| format!("[{}]\n{}", l.name, l.content))
                    .collect::<Vec<_>>()
                    .join("\n\n");
                format!("=== Server: {} ===\n{}", s.alias, log_str)
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let raw_slice = sk_config::truncate_utf8(&raw_content, 8000);

    let user_prompt = format!(
        "SK telah mengumpulkan log dari semua server yang dimonitor dalam 24 jam terakhir.\n\nLog yang terkumpul:\n{}\n\nAnalisis log di atas dan buat ringkasan untuk Kak {}:\n1. Server mana yang memiliki masalah serius?\n2. Warning yang perlu diperhatikan?\n3. Apakah ada pola error yang berulang?\n4. Server mana yang bersih tanpa masalah?\n\nSampaikan dengan gaya SK yang tenang dan informatif.\nGunakan format yang mudah dibaca.\nJangan gunakan karakter Markdown seperti *, _, [, ], (, ).",
        raw_slice, admin_name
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

    match ai.chat_completion(pool, &messages, 1024).await {
        Ok(res) if !res.trim().is_empty() => res,
        _ => "SK gagal menghubungi AI untuk analisis log.".to_string(),
    }
}
