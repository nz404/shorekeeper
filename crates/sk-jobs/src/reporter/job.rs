use chrono::{Datelike, Timelike, Utc, Weekday};
use chrono_tz::Tz;
use sqlx::MySqlPool;
use std::sync::Arc;
use teloxide::prelude::*;
use tokio_util::sync::CancellationToken;
use tracing::info;

use sk_ai::client::AIService;
use sk_infra::proxmox::ProxmoxClient;
use sk_infra::ssh::SSHService;

use super::{
    build_daily_report, build_weekly_report, load_report_schedule, send_report_to_destinations,
    SharedReportSchedules,
};
use crate::uptime::UptimeTracker;

pub fn spawn_reporter_job(
    bot: Bot,
    pool: MySqlPool,
    default_chat_id: String,
    schedules: SharedReportSchedules,
    ssh: Arc<SSHService>,
    proxmox: Arc<ProxmoxClient>,
    ai: Arc<AIService>,
    uptime: Arc<UptimeTracker>,
    admin_name: String,
    tz: Tz,
    cancel: CancellationToken,
) {
    tokio::spawn(async move {
        let _ = sk_db::repo::telegram::set_report_subscription(&pool, &default_chat_id, true).await;
        load_report_schedule(&pool, &schedules).await;

        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    info!("Reporter job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let now_local = Utc::now().with_timezone(&tz);
                    let hour = now_local.hour();
                    let minute = now_local.minute();

                    let sched = schedules.read().await.clone();

                    if sched.pagi.enabled && sched.pagi.hour == hour && sched.pagi.minute == minute {
                        let report = build_daily_report("pagi", &pool, &ssh, &proxmox, &ai, &admin_name, &tz).await;
                        send_report_to_destinations(&bot, &pool, &default_chat_id, &report).await;
                    }
                    if sched.malam.enabled && sched.malam.hour == hour && sched.malam.minute == minute {
                        let report = build_daily_report("malam", &pool, &ssh, &proxmox, &ai, &admin_name, &tz).await;
                        send_report_to_destinations(&bot, &pool, &default_chat_id, &report).await;
                    }
                    if now_local.weekday() == Weekday::Mon && hour == 9 && minute == 0 {
                        let report = build_weekly_report(&pool, &proxmox, &ai, &uptime, &admin_name, &tz).await;
                        send_report_to_destinations(&bot, &pool, &default_chat_id, &report).await;
                    }
                }
            }
        }
    });
}
