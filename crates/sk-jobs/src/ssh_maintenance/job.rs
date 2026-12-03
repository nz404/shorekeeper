use chrono::{Timelike, Utc};
use chrono_tz::Tz;
use sqlx::MySqlPool;
use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::ChatId;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

use sk_infra::ssh::SSHService;

use super::{get_ssh_maintenance_config, start_ssh_package_upgrade};

pub fn spawn_ssh_maintenance_job(
    bot: Bot,
    pool: MySqlPool,
    chat_id: i64,
    ssh: Arc<SSHService>,
    tz: Tz,
    cancel: CancellationToken,
) {
    info!("SSH maintenance memeriksa interval hari setiap menit dan menjalankan pada pukul 03.00 (jika diaktifkan).");
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    info!("SSH maintenance job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let now_local = Utc::now().with_timezone(&tz);
                    if now_local.hour() != 3 || now_local.minute() != 0 {
                        continue;
                    }

                    let config = match get_ssh_maintenance_config(&pool).await {
                        Ok(c) => c,
                        Err(e) => {
                            error!("Gagal membaca config SSH maintenance: {}", e);
                            continue;
                        }
                    };

                    if !config.enabled || config.aliases.is_empty() {
                        continue;
                    }

                    let interval_ms = (config.interval_days as i64) * 24 * 60 * 60 * 1000;
                    let now_ms = Utc::now().timestamp_millis();
                    let Some(last_run) = config.last_run_at else { continue };
                    // Margin 1 jam: last_run dicatat beberapa detik setelah 03:00, sedangkan cek hanya
                    // terjadi tepat di menit 03:00. Tanpa margin, selisih selalu sedikit < interval
                    // dan jadwal mundur sehari (7 hari jadi 8 hari).
                    if now_ms - last_run < interval_ms - 3_600_000 {
                        continue;
                    }

                    match start_ssh_package_upgrade(pool.clone(), ssh.clone(), config.aliases.clone()).await {
                        Ok(run_id) => {
                            info!("SSH maintenance dimulai untuk {}; interval {} hari.", config.aliases.join(", "), config.interval_days);
                            let bot_c = bot.clone();
                            let pool_c = pool.clone();
                            tokio::spawn(async move {
                                notify_scheduled_run(bot_c, pool_c, chat_id, run_id).await;
                            });
                        }
                        Err(e) => {
                            error!("SSH maintenance terjadwal gagal dimulai: {}", e);
                        }
                    }
                }
            }
        }
    });
}

async fn notify_scheduled_run(bot: Bot, pool: MySqlPool, chat_id: i64, run_id: String) {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(12 * 3600);
    while tokio::time::Instant::now() < deadline {
        match sk_db::repo::maintenance::get_runs(&pool, Some(&run_id), 50).await {
            Ok(runs)
                if !runs.is_empty()
                    && runs
                        .iter()
                        .all(|r| r.status == "success" || r.status == "failed") =>
            {
                for run in runs {
                    let out = run
                        .output
                        .unwrap_or_else(|| "(tidak ada output)".to_string());
                    let short = sk_config::truncate_utf8(&out, 3000);
                    let msg = format!(
                        "SSH maintenance terjadwal {} · {}\n{}",
                        if run.status == "success" {
                            "BERHASIL"
                        } else {
                            "GAGAL"
                        },
                        run.alias,
                        short
                    );
                    let _ = bot.send_message(ChatId(chat_id), msg).await;
                }
                return;
            }
            Err(e) => {
                error!("Gagal polling hasil SSH maintenance {}: {}", run_id, e);
                return;
            }
            _ => {}
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
    let _ = bot.send_message(
        ChatId(chat_id),
        format!("SSH maintenance terjadwal {} masih berjalan atau timeout. Lihat hasilnya di dashboard web.", run_id),
    ).await;
}
