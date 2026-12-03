use crate::alert::send_alert_to_subscribers;
use sk_ai::client::AIService;
use sk_ai::persona::wrap_with_sk_voice;
use sk_db::models::PingTarget;
use sk_infra::ping::PingChecker;
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;
use teloxide::prelude::*;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

#[derive(Clone, Default)]
pub struct PingMonitorState {
    pub last_status: Arc<RwLock<HashMap<i32, bool>>>,
}

impl PingMonitorState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn spawn_ping_monitor_job(
    bot: Bot,
    pool: MySqlPool,
    alert_chat_ids: Vec<String>,
    ping_checker: Arc<PingChecker>,
    ping_state: PingMonitorState,
    ai: Arc<AIService>,
    admin_name: String,
    cancel: CancellationToken,
) {
    info!("📡 Ping Monitor aktif | Interval: 60s");
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    info!("Ping monitor job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let targets = match sk_db::repo::ping::get_targets(&pool).await {
                        Ok(t) => t,
                        Err(e) => {
                            error!("Ping monitor get_targets error: {}", e);
                            continue;
                        }
                    };

                    if targets.is_empty() {
                        continue;
                    }

                    for target in targets {
                        let res = if target.r#type == "http" {
                            ping_checker.check_http(&target.target).await
                        } else {
                            ping_checker.check_ip(&target.target).await
                        };

                        let _ = sk_db::repo::ping::save_status(
                            &pool,
                            target.id,
                            res.is_up,
                            res.latency_ms,
                        ).await;

                        let prev = {
                            let mut map = ping_state.last_status.write().await;
                            let p = map.get(&target.id).copied();
                            map.insert(target.id, res.is_up);
                            p
                        };

                        if let Some(was_up) = prev {
                            if was_up != res.is_up {
                                let alert = format_ping_alert(&ai, &pool, &admin_name, &target, res.is_up, res.latency_ms.unwrap_or(0) as u32).await;
                                send_alert_to_subscribers(&bot, &pool, &alert_chat_ids, &alert, None).await;
                            }
                        }
                    }
                }
            }
        }
    });
}

async fn format_ping_alert(
    ai: &AIService,
    pool: &MySqlPool,
    admin_name: &str,
    target: &PingTarget,
    is_up: bool,
    latency_ms: u32,
) -> String {
    let icon = if is_up { "🟢" } else { "🔴" };
    let status = if is_up { "PULIH" } else { "DOWN" };
    let type_icon = if target.r#type == "http" {
        "🌐"
    } else {
        "📡"
    };
    let detail = if is_up {
        format!("\n⚡ Latensi: {}ms", latency_ms)
    } else {
        "\n⏱️ Tidak merespons dalam 10 detik".to_string()
    };

    let raw = format!(
        "{} {}: {} {} ({}){}",
        icon, status, type_icon, target.name, target.target, detail
    );
    let ctx = if is_up { "troubleshoot" } else { "alert" };
    wrap_with_sk_voice(ai, pool, admin_name, ctx, &raw, None).await
}
