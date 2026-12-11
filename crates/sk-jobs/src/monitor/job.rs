use std::collections::HashMap;
use std::sync::Arc;

use sqlx::MySqlPool;
use teloxide::prelude::*;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

use sk_ai::client::AIService;
use sk_ai::mood::{calculate_mood, MoodState, ServerStatus};
use sk_ai::persona::wrap_with_sk_voice;
use sk_config::AppConfig;
use sk_db::models::ServerAlias;
use sk_infra::proxmox::ProxmoxClient;
use sk_infra::ssh::SSHService;

use crate::alert::send_alert_to_subscribers;
use crate::autofix::{create_pending_fix, DetectedIssue, PendingFixStore};
use crate::legacy_markdown;
use crate::uptime::UptimeTracker;

use super::metrics::{get_server_metrics, safe_report_text};

pub fn spawn_monitor_job(
    bot: Bot,
    pool: MySqlPool,
    config: Arc<AppConfig>,
    ssh: Arc<SSHService>,
    proxmox: Arc<ProxmoxClient>,
    ai: Arc<AIService>,
    uptime: Arc<UptimeTracker>,
    fix_store: PendingFixStore,
    mood_state: Arc<RwLock<MoodState>>,
    cancel: CancellationToken,
) {
    info!(
        "Monitor aktif | Proxmox: setiap 60s | SSH: setiap {}s",
        config.monitoring.interval_ms / 1000
    );

    // Proxmox status poller (60s)
    let bot_p = bot.clone();
    let pool_p = pool.clone();
    let cfg_p = config.clone();
    let prox_p = proxmox.clone();
    let up_p = uptime.clone();
    let cancel_p = cancel.clone();

    tokio::spawn(async move {
        let mut last_status: HashMap<String, String> = HashMap::new();
        let clusters: Vec<sk_infra::proxmox::PveCluster> =
            sk_db::repo::proxmox::get_all_clusters(&pool_p)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect();

        if let Ok(initial) = prox_p.get_resources(&clusters).await {
            for r in initial {
                let id = format!("{}:{}", r.cluster_id, r.vmid.unwrap_or(0));
                let status = r.status.clone().unwrap_or_default();
                let name = r.name.clone().unwrap_or_else(|| id.clone());
                last_status.insert(id, status.clone());
                up_p.init_status(&name, status == "running").await;
            }
        }

        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = cancel_p.cancelled() => {
                    info!("Proxmox monitor job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let clusters: Vec<sk_infra::proxmox::PveCluster> = sk_db::repo::proxmox::get_all_clusters(&pool_p)
                        .await
                        .unwrap_or_default()
                        .into_iter()
                        .map(Into::into)
                        .collect();

                    match prox_p.get_resources(&clusters).await {
                        Ok(resources) => {
                            for r in resources {
                                let id = format!("{}:{}", r.cluster_id, r.vmid.unwrap_or(0));
                                let status = r.status.unwrap_or_default();
                                let name = r.name.unwrap_or_else(|| id.clone());
                                if let Some(prev) = last_status.get(&id) {
                                    if prev == "running" && status == "stopped" {
                                        let msg = format!("WARNING: *VM/LXC {}* (ID: {}) offline!", name, id);
                                        send_alert_to_subscribers(&bot_p, &pool_p, &cfg_p.telegram.alert_chat_ids, &msg, Some(legacy_markdown())).await;
                                        up_p.record_event(&pool_p, &name, false).await;
                                    } else if prev == "stopped" && status == "running" {
                                        let msg = format!("OK: *VM/LXC {}* (ID: {}) online kembali!", name, id);
                                        send_alert_to_subscribers(&bot_p, &pool_p, &cfg_p.telegram.alert_chat_ids, &msg, Some(legacy_markdown())).await;
                                        up_p.record_event(&pool_p, &name, true).await;
                                    }
                                }
                                last_status.insert(id, status);
                            }
                        }
                        Err(e) => {
                            error!("Proxmox status poll failed: {}", e);
                        }
                    }
                }
            }
        }
    });

    // SSH threshold monitor
    tokio::spawn(async move {
        let interval_dur =
            std::time::Duration::from_millis(config.monitoring.interval_ms.max(10_000));
        let mut interval = tokio::time::interval(interval_dur);
        let primary_chat_id: i64 = config.telegram.primary_chat_id.parse().unwrap_or(0);

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    info!("SSH monitor job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let monitor_list = match sk_db::repo::alias::get_monitor_servers(&pool).await {
                        Ok(l) => l,
                        Err(e) => {
                            error!("SSH Monitor get_monitor_servers error: {}", e);
                            continue;
                        }
                    };
                    if monitor_list.is_empty() {
                        continue;
                    }

                    let all_aliases = sk_db::repo::alias::get_all_aliases(&pool).await.unwrap_or_default();
                    let valid: Vec<ServerAlias> = all_aliases
                        .into_iter()
                        .filter(|a| monitor_list.contains(&a.alias))
                        .collect();

                    if valid.is_empty() {
                        continue;
                    }

                    let mut results = Vec::with_capacity(valid.len());
                    for s in &valid {
                        results.push(get_server_metrics(&ssh, s).await);
                    }

                    let mut statuses = Vec::with_capacity(results.len());
                    for m in &results {
                        uptime.record_event(&pool, &m.alias, m.error.is_none()).await;
                        statuses.push(ServerStatus {
                            alias: m.alias.clone(),
                            online: m.error.is_none(),
                            cpu: m.cpu as f32,
                            ram: m.ram_pct as f32,
                            disk: m.disks.iter().map(|d| d.used_pct as f32).fold(0.0_f32, f32::max),
                            errors: 0,
                        });
                    }

                    {
                        let mut ms = mood_state.write().await;
                        *ms = calculate_mood(&statuses, &config.admin_name);
                    }

                    // Build alert message
                    let mut alerts = Vec::new();
                    for m in &results {
                        if let Some(ref err) = m.error {
                            alerts.push(format!("Error: *{}* — {}", safe_report_text(&m.alias), safe_report_text(err)));
                            continue;
                        }
                        let mut lines = Vec::new();
                        if m.cpu > config.monitoring.cpu_threshold as f64 {
                            lines.push(format!("- WARNING: CPU: `{:.1}%` (>{}%)", m.cpu, config.monitoring.cpu_threshold));
                        }
                        if m.ram_pct > config.monitoring.ram_threshold {
                            lines.push(format!("- WARNING: RAM: `{}/{}MB ({}%)` (>{}%)", m.ram_used, m.ram_total, m.ram_pct, config.monitoring.ram_threshold));
                        }
                        if let Some(ref derr) = m.disk_error {
                            lines.push(format!("- Disk: {}", derr));
                        }
                        for d in &m.disks {
                            if d.used_pct > config.monitoring.disk_threshold as u32 {
                                lines.push(format!("- WARNING: Disk `{}`: `{}%` (>{}%)", d.mount, d.used_pct, config.monitoring.disk_threshold));
                            }
                        }
                        if !lines.is_empty() {
                            alerts.push(format!("WARNING: *{}*\n{}", safe_report_text(&m.alias), lines.join("\n")));
                        }
                    }

                    if !alerts.is_empty() {
                        let raw_alert = alerts.join("\n\n");
                        let voiced = wrap_with_sk_voice(&ai, &pool, &config.admin_name, "alert", &raw_alert, None).await;
                        send_alert_to_subscribers(&bot, &pool, &config.telegram.alert_chat_ids, &voiced, None).await;
                    }

                    // Auto-fix triggers
                    if primary_chat_id != 0 {
                        for m in &results {
                            if let Some(ref err) = m.error {
                                create_pending_fix(
                                    &bot,
                                    primary_chat_id,
                                    DetectedIssue {
                                        issue_type: "service_down".into(),
                                        severity: "critical".into(),
                                        alias: m.alias.clone(),
                                        detail: format!("Server {} tidak dapat dihubungi: {}", m.alias, err),
                                        cpu: None,
                                        ram: None,
                                        disk: None,
                                    },
                                    &fix_store,
                                    &ai,
                                    &pool,
                                    &config.admin_name,
                                ).await;
                                continue;
                            }
                            if m.cpu > config.monitoring.cpu_threshold as f64 {
                                create_pending_fix(
                                    &bot,
                                    primary_chat_id,
                                    DetectedIssue {
                                        issue_type: "high_cpu".into(),
                                        severity: if m.cpu > 95.0 { "critical" } else { "warning" }.into(),
                                        alias: m.alias.clone(),
                                        detail: format!("CPU pada {} tinggi: {:.1}%", m.alias, m.cpu),
                                        cpu: Some(m.cpu),
                                        ram: None,
                                        disk: None,
                                    },
                                    &fix_store,
                                    &ai,
                                    &pool,
                                    &config.admin_name,
                                ).await;
                            }
                            if m.ram_pct > config.monitoring.ram_threshold {
                                create_pending_fix(
                                    &bot,
                                    primary_chat_id,
                                    DetectedIssue {
                                        issue_type: "high_ram".into(),
                                        severity: if m.ram_pct > 95 { "critical" } else { "warning" }.into(),
                                        alias: m.alias.clone(),
                                        detail: format!("RAM pada {} tinggi: {}% ({}/{}MB)", m.alias, m.ram_pct, m.ram_used, m.ram_total),
                                        cpu: None,
                                        ram: Some(m.ram_pct as i64),
                                        disk: None,
                                    },
                                    &fix_store,
                                    &ai,
                                    &pool,
                                    &config.admin_name,
                                ).await;
                            }
                            for d in &m.disks {
                                if d.used_pct > config.monitoring.disk_threshold as u32 {
                                    create_pending_fix(
                                        &bot,
                                        primary_chat_id,
                                        DetectedIssue {
                                            issue_type: "disk_full".into(),
                                            severity: if d.used_pct > 95 { "critical" } else { "warning" }.into(),
                                            alias: m.alias.clone(),
                                            detail: format!("Disk {} pada {} hampir penuh: {}%", d.mount, m.alias, d.used_pct),
                                            cpu: None,
                                            ram: None,
                                            disk: Some(d.used_pct as i32),
                                        },
                                        &fix_store,
                                        &ai,
                                        &pool,
                                        &config.admin_name,
                                    ).await;
                                }
                            }
                        }
                    }
                }
            }
        }
    });
}
