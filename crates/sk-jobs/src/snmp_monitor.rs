use crate::alert::send_alert_to_subscribers;
use sk_infra::snmp::{SnmpConnectionParams, SnmpService};
use sqlx::MySqlPool;
use std::sync::Arc;
use teloxide::prelude::*;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

pub fn spawn_snmp_monitor_job(
    bot: Bot,
    pool: MySqlPool,
    alert_chat_ids: Vec<String>,
    enable_snmp: bool,
    snmp: Arc<SnmpService>,
    cancel: CancellationToken,
) {
    if !enable_snmp {
        info!("SNMP monitoring dinonaktifkan melalui ENABLE_SNMP_MONITOR=false.");
        return;
    }

    info!("SNMP Monitor aktif | Interval: 120s");
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(120));
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    info!("SNMP monitor job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let devices = match sk_db::repo::snmp::get_snmp_monitor_targets(&pool).await {
                        Ok(d) => d,
                        Err(e) => {
                            error!("[SNMP Monitor Job Error] {}", e);
                            continue;
                        }
                    };

                    for device in devices {
                        let params = SnmpConnectionParams {
                            id: device.id,
                            host: device.host.clone(),
                            port: device.port,
                            version: device.version.clone(),
                            community: device.community.clone(),
                            v3_user: device.v3_user.clone(),
                            auth_protocol: device.auth_protocol.clone(),
                            auth_key: device.auth_key.clone(),
                            priv_protocol: device.priv_protocol.clone(),
                            priv_key: device.priv_key.clone(),
                        };

                        match snmp.collect_metrics(&params).await {
                            Ok(metrics) => {
                                let rx_rate = metrics.rx_mbps.map(|v| format!("{:.2} Mbps", v)).unwrap_or_else(|| "0 Mbps".to_string());
                                let tx_rate = metrics.tx_mbps.map(|v| format!("{:.2} Mbps", v)).unwrap_or_else(|| "0 Mbps".to_string());
                                let _sys_descr = metrics.sys_descr.as_deref().unwrap_or("");

                                let update = sk_db::repo::snmp::SnmpMetricsUpdate {
                                    sys_name: &metrics.sys_name,
                                    sys_descr: metrics.sys_descr.as_deref(),
                                    uptime: &metrics.uptime,
                                    cpu_percent: metrics.cpu_percent,
                                    memory_percent: metrics.memory_percent,
                                    rx_rate: &rx_rate,
                                    tx_rate: &tx_rate,
                                };

                                if let Err(e) = sk_db::repo::snmp::update_snmp_device_metrics(
                                    &pool,
                                    device.id,
                                    update,
                                ).await {
                                    error!("[SNMP DB Update Error {}] {}", device.alias, e);
                                }

                                if device.status == "down" {
                                    let msg = format!("OK: SNMP kembali online: {}\nUptime: {}", device.alias, metrics.uptime);
                                    send_alert_to_subscribers(&bot, &pool, &alert_chat_ids, &msg, None).await;
                                }

                                if let Some(cpu) = metrics.cpu_percent {
                                    if cpu > 90 && device.cpu_percent.unwrap_or(0) <= 90 {
                                        let msg = format!("WARNING: High CPU Alert: {}\nLoad: {}% | Up: {}", device.alias, cpu, metrics.uptime);
                                        send_alert_to_subscribers(&bot, &pool, &alert_chat_ids, &msg, None).await;
                                    }
                                }
                            }
                            Err(e) => {
                                let msg = e.to_string();
                                error!("[SNMP Error {}] {}", device.alias, msg);
                                let _ = sk_db::repo::snmp::mark_snmp_device_down(&pool, device.id, &msg).await;
                                if device.status != "down" {
                                    let err_short = sk_config::truncate_utf8(&msg, 250);
                                    let alert = format!("DOWN: SNMP offline: {}\nError: {}", device.alias, err_short);
                                    send_alert_to_subscribers(&bot, &pool, &alert_chat_ids, &alert, None).await;
                                }
                            }
                        }
                    }
                }
            }
        }
    });
}
