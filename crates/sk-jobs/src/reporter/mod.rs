//! Scheduled daily and weekly infrastructure reports and their destinations.

use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::ChatId;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

mod job;
mod reports;

pub use job::spawn_reporter_job;
pub use reports::{build_daily_report, build_weekly_report};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSchedule {
    pub hour: u32,
    pub minute: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSchedules {
    pub pagi: ReportSchedule,
    pub malam: ReportSchedule,
}

impl Default for ReportSchedules {
    fn default() -> Self {
        Self {
            pagi: ReportSchedule {
                hour: 9,
                minute: 0,
                enabled: true,
            },
            malam: ReportSchedule {
                hour: 18,
                minute: 0,
                enabled: true,
            },
        }
    }
}

pub type SharedReportSchedules = Arc<RwLock<ReportSchedules>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportDestination {
    pub chat_id: String,
    pub enabled: bool,
    pub title: Option<String>,
}

pub fn split_telegram_message(message: &str, max_len: usize) -> Vec<String> {
    let mut parts = Vec::new();
    let mut remaining = message;

    while remaining.chars().count() > max_len {
        let mut byte_end = remaining
            .char_indices()
            .nth(max_len)
            .map(|(idx, _)| idx)
            .unwrap_or(remaining.len());

        if let Some(nl) = remaining[..byte_end].rfind('\n') {
            if nl > byte_end / 2 {
                byte_end = nl + 1;
            }
        }
        parts.push(remaining[..byte_end].to_string());
        remaining = &remaining[byte_end..];
    }

    if !remaining.is_empty() {
        parts.push(remaining.to_string());
    }
    parts
}

pub async fn get_report_destinations(
    pool: &MySqlPool,
    default_chat_id: &str,
) -> Result<Vec<ReportDestination>, String> {
    let rows = sk_db::repo::telegram::get_report_subscribers_raw(pool)
        .await
        .map_err(|e| e.to_string())?;
    let groups = sk_db::repo::telegram::get_groups(pool)
        .await
        .map_err(|e| e.to_string())?;

    let enabled_map: HashMap<String, bool> =
        rows.into_iter().map(|(id, en)| (id, en != 0)).collect();
    let titles: HashMap<String, String> = groups
        .into_iter()
        .filter(|g| g.active != 0)
        .map(|g| (g.chat_id, g.title))
        .collect();

    let mut all_ids = HashSet::new();
    if !default_chat_id.is_empty() {
        all_ids.insert(default_chat_id.to_string());
    }
    all_ids.extend(titles.keys().cloned());
    all_ids.extend(enabled_map.keys().cloned());

    let list = all_ids
        .into_iter()
        .filter(|id| !id.is_empty())
        .map(|id| ReportDestination {
            enabled: enabled_map
                .get(&id)
                .copied()
                .unwrap_or_else(|| id == default_chat_id),
            title: titles.get(&id).cloned(),
            chat_id: id,
        })
        .collect();

    Ok(list)
}

pub async fn send_report_to_destinations(
    bot: &Bot,
    pool: &MySqlPool,
    default_chat_id: &str,
    report: &str,
) {
    let destinations = match get_report_destinations(pool, default_chat_id).await {
        Ok(d) => d.into_iter().filter(|x| x.enabled).collect::<Vec<_>>(),
        Err(e) => {
            error!("Gagal mengambil tujuan laporan: {}", e);
            return;
        }
    };

    if destinations.is_empty() {
        warn!("WARNING: Laporan terjadwal tidak dikirim: belum ada tujuan laporan aktif.");
        return;
    }

    let parts = split_telegram_message(report, 3900);
    for dest in destinations {
        if let Ok(cid) = dest.chat_id.parse::<i64>() {
            for (idx, part) in parts.iter().enumerate() {
                let heading = if parts.len() > 1 {
                    format!("Laporan (bagian {}/{})\n", idx + 1, parts.len())
                } else {
                    String::new()
                };
                if let Err(e) = bot
                    .send_message(ChatId(cid), format!("{}{}", heading, part))
                    .await
                {
                    error!(
                        "Gagal mengirim laporan ke Telegram chat {}: {}",
                        dest.chat_id, e
                    );
                }
            }
        }
    }
}

pub async fn load_report_schedule(pool: &MySqlPool, schedules: &SharedReportSchedules) {
    let keys = [
        "report_pagi",
        "report_malam",
        "report_pagi_enabled",
        "report_malam_enabled",
    ];
    let stored = sk_db::repo::settings::get_settings_batch(pool, &keys)
        .await
        .unwrap_or_default();

    let mut w = schedules.write().await;
    if let Some(p) = stored.get("report_pagi") {
        let parts: Vec<_> = p.split(':').filter_map(|s| s.parse::<u32>().ok()).collect();
        if parts.len() == 2 && parts[0] <= 23 && parts[1] <= 59 {
            w.pagi.hour = parts[0];
            w.pagi.minute = parts[1];
        }
    }
    if let Some(m) = stored.get("report_malam") {
        let parts: Vec<_> = m.split(':').filter_map(|s| s.parse::<u32>().ok()).collect();
        if parts.len() == 2 && parts[0] <= 23 && parts[1] <= 59 {
            w.malam.hour = parts[0];
            w.malam.minute = parts[1];
        }
    }
    if let Some(pe) = stored.get("report_pagi_enabled") {
        if pe == "true" || pe == "false" {
            w.pagi.enabled = pe == "true";
        }
    }
    if let Some(me) = stored.get("report_malam_enabled") {
        if me == "true" || me == "false" {
            w.malam.enabled = me == "true";
        }
    }
    info!(
        "Jadwal laporan: pagi {} {:02}:{:02}, malam {} {:02}:{:02}",
        if w.pagi.enabled { "aktif" } else { "nonaktif" },
        w.pagi.hour,
        w.pagi.minute,
        if w.malam.enabled { "aktif" } else { "nonaktif" },
        w.malam.hour,
        w.malam.minute
    );
}
