use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use chrono_tz::Tz;
use regex::Regex;
use sqlx::MySqlPool;
use teloxide::prelude::*;
use teloxide::types::ChatId;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

#[derive(Debug, Clone)]
pub struct ParsedReminder {
    pub remind_at: NaiveDateTime,
    pub repeat_type: String,
    pub message: String,
    pub valid: bool,
    pub error: Option<String>,
}

fn bulan_index(s: &str) -> Option<u32> {
    match s {
        "januari" | "jan" => Some(1),
        "februari" | "feb" => Some(2),
        "maret" | "mar" => Some(3),
        "april" | "apr" => Some(4),
        "mei" => Some(5),
        "juni" | "jun" => Some(6),
        "juli" | "jul" => Some(7),
        "agustus" | "agu" => Some(8),
        "september" | "sep" => Some(9),
        "oktober" | "okt" => Some(10),
        "november" | "nov" => Some(11),
        "desember" | "des" => Some(12),
        _ => None,
    }
}

pub fn parse_reminder_text(input: &str, tz: &Tz) -> ParsedReminder {
    let now_tz = Utc::now().with_timezone(tz);
    let now_naive = now_tz.naive_local();
    let lower = input.to_lowercase().trim().to_string();

    let mut remind_at = now_naive;
    let mut repeat_type = "none".to_string();
    let prefix_re = Regex::new(r"(?i)^(ingatkan|remind|ingat)\s+(saya\s+)?").unwrap();
    let mut message = prefix_re.replace(input.trim(), "").trim().to_string();
    let mut time_set = false;
    let mut date_set = false;

    // Tanggal + bulan: "15 april", "5 januari"
    let tgl_bulan_re = Regex::new(
        r"(\d{1,2})\s+(januari|februari|maret|april|mei|juni|juli|agustus|september|oktober|november|desember|jan|feb|mar|apr|jun|jul|agu|sep|okt|nov|des)"
    ).unwrap();
    if let Some(caps) = tgl_bulan_re.captures(&lower) {
        if let (Ok(day), Some(month)) = (caps[1].parse::<u32>(), bulan_index(&caps[2])) {
            let mut year = now_naive.year();
            if let Some(d) = NaiveDate::from_ymd_opt(year, month, day) {
                let candidate = NaiveDateTime::new(d, remind_at.time());
                if candidate <= now_naive {
                    year += 1;
                }
                if let Some(d2) = NaiveDate::from_ymd_opt(year, month, day) {
                    remind_at = NaiveDateTime::new(d2, remind_at.time());
                    date_set = true;
                    message = message.replace(&caps[0], "").trim().to_string();
                }
            }
        }
    }

    // Format: "15/04" atau "15/04/2025"
    let tgl_slash_re = Regex::new(r"(\d{1,2})/(\d{1,2})(?:/(\d{4}))?").unwrap();
    if !date_set {
        if let Some(caps) = tgl_slash_re.captures(&lower) {
            if let (Ok(day), Ok(month)) = (caps[1].parse::<u32>(), caps[2].parse::<u32>()) {
                let explicit_year = caps.get(3).and_then(|m| m.as_str().parse::<i32>().ok());
                let mut year = explicit_year.unwrap_or_else(|| now_naive.year());
                if let Some(d) = NaiveDate::from_ymd_opt(year, month, day) {
                    let candidate = NaiveDateTime::new(d, remind_at.time());
                    if candidate <= now_naive && explicit_year.is_none() {
                        year += 1;
                    }
                    if let Some(d2) = NaiveDate::from_ymd_opt(year, month, day) {
                        remind_at = NaiveDateTime::new(d2, remind_at.time());
                        date_set = true;
                        message = message.replace(&caps[0], "").trim().to_string();
                    }
                }
            }
        }
    }

    // Relative: "30 menit lagi", "2 jam lagi"
    let rel_re = Regex::new(r"(\d+)\s*(menit|jam)\s*lagi").unwrap();
    if let Some(caps) = rel_re.captures(&lower) {
        if let Ok(val) = caps[1].parse::<i64>() {
            let delta = if &caps[2] == "jam" {
                Duration::hours(val)
            } else {
                Duration::minutes(val)
            };
            remind_at = now_naive + delta;
            time_set = true;
            date_set = true;
            message = message.replace(&caps[0], "").trim().to_string();
        }
    }

    // Jam: "jam 10", "jam 10:30", "jam 10 pagi/siang/sore/malam"
    let jam_re = Regex::new(r"jam\s+(\d{1,2})(?:[.:](\d{2}))?\s*(pagi|siang|sore|malam)?").unwrap();
    if !time_set {
        if let Some(caps) = jam_re.captures(&lower) {
            if let Ok(mut hour) = caps[1].parse::<u32>() {
                let min = caps
                    .get(2)
                    .and_then(|m| m.as_str().parse::<u32>().ok())
                    .unwrap_or(0);
                let sesi = caps.get(3).map(|m| m.as_str());
                if (matches!(sesi, Some("sore") | Some("malam")) && hour < 12)
                    || (sesi.is_none() && hour <= 6)
                {
                    hour += 12;
                }
                if let Some(t) = NaiveTime::from_hms_opt(hour % 24, min % 60, 0) {
                    remind_at = NaiveDateTime::new(remind_at.date(), t);
                    if !date_set && remind_at <= now_naive {
                        remind_at += Duration::days(1);
                    }
                    time_set = true;
                    message = message.replace(&caps[0], "").trim().to_string();
                }
            }
        }
    }

    // Pukul: "pukul 09.00", "09:00", "16.50"
    let puk_re = Regex::new(r"(?:pukul\s+)?(\d{1,2})[.:](\d{2})(?:\b|$)").unwrap();
    if !time_set {
        if let Some(caps) = puk_re.captures(&lower) {
            if let (Ok(hour), Ok(min)) = (caps[1].parse::<u32>(), caps[2].parse::<u32>()) {
                if let Some(t) = NaiveTime::from_hms_opt(hour % 24, min % 60, 0) {
                    remind_at = NaiveDateTime::new(remind_at.date(), t);
                    if !date_set && remind_at <= now_naive {
                        remind_at += Duration::days(1);
                    }
                    time_set = true;
                    message = message.replace(&caps[0], "").trim().to_string();
                }
            }
        }
    }

    // Besok
    if lower.contains("besok") && !date_set {
        remind_at += Duration::days(1);
        if !time_set {
            if let Some(t) = NaiveTime::from_hms_opt(9, 0, 0) {
                remind_at = NaiveDateTime::new(remind_at.date(), t);
            }
        }
        date_set = true;
        let besok_re = Regex::new(r"(?i)besok").unwrap();
        message = besok_re.replace(&message, "").trim().to_string();
    }

    // Lusa
    if lower.contains("lusa") && !date_set {
        remind_at += Duration::days(2);
        if !time_set {
            if let Some(t) = NaiveTime::from_hms_opt(9, 0, 0) {
                remind_at = NaiveDateTime::new(remind_at.date(), t);
            }
        }
        date_set = true;
        let lusa_re = Regex::new(r"(?i)lusa").unwrap();
        message = lusa_re.replace(&message, "").trim().to_string();
    }

    // Repeat
    if lower.contains("setiap hari") || lower.contains("tiap hari") {
        repeat_type = "daily".to_string();
        let re = Regex::new(r"(?i)setiap\s+hari|tiap\s+hari").unwrap();
        message = re.replace(&message, "").trim().to_string();
    }
    if lower.contains("setiap minggu") || lower.contains("tiap minggu") {
        repeat_type = "weekly".to_string();
        let re = Regex::new(r"(?i)setiap\s+minggu|tiap\s+minggu").unwrap();
        message = re.replace(&message, "").trim().to_string();
    }

    if !time_set && !date_set {
        return ParsedReminder {
            remind_at,
            repeat_type,
            message,
            valid: false,
            error: Some(
                "SK tidak bisa parse waktu. Coba:\n• `ingatkan jam 10 malam restart nginx`\n• `ingatkan 15 april jam 9 pagi meeting`\n• `ingatkan 30 menit lagi cek backup`\n• `ingatkan setiap hari jam 8 pagi cek server`".to_string(),
            ),
        };
    }

    let clean_msg = prefix_re.replace(&message, "").trim().to_string();
    let multi_space = Regex::new(r"\s+").unwrap();
    let final_msg = multi_space.replace_all(&clean_msg, " ").trim().to_string();
    let final_msg = if final_msg.is_empty() {
        "Pengingat dari SK".to_string()
    } else {
        final_msg
    };

    ParsedReminder {
        remind_at,
        repeat_type,
        message: final_msg,
        valid: true,
        error: None,
    }
}

pub fn format_waktu(dt: &NaiveDateTime) -> String {
    dt.format("%d %b %Y, %H:%M").to_string()
}

pub fn spawn_reminder_job(
    bot: Bot,
    pool: MySqlPool,
    chat_id: i64,
    tz: Tz,
    cancel: CancellationToken,
) {
    info!("⏰ Reminder job aktif");
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    info!("Reminder job dihentikan.");
                    break;
                }
                _ = interval.tick() => {
                    let now_local = Utc::now().with_timezone(&tz).naive_local();
                    match sk_db::repo::reminder::get_due_reminders(&pool, now_local).await {
                        Ok(due) => {
                            for r in due {
                                // Kirim ke pembuat pengingat (di chat pribadi chat_id == user_id);
                                // fallback ke chat admin utama jika user_id tidak valid.
                                let target = if r.user_id != 0 { r.user_id } else { chat_id };
                                // Teks polos: isi pengingat dari user bisa berisi _ * ` yang
                                // merusak parsing Markdown dan membuat pengingat tidak terkirim.
                                let text = format!(
                                    "⏰ Pengingat SK!\n\n{}\n\nDijadwalkan: {}",
                                    r.message,
                                    format_waktu(&r.remind_at)
                                );
                                if let Err(e) = bot.send_message(ChatId(target), text).await {
                                    error!("Gagal kirim reminder {} ke {}: {}", r.id, target, e);
                                }

                                let step = match r.repeat_type.as_str() {
                                    "daily" => Some(Duration::days(1)),
                                    "weekly" => Some(Duration::days(7)),
                                    _ => None,
                                };
                                match step {
                                    Some(step) => {
                                        // Lompat sampai lewat "sekarang"; kalau bot sempat mati beberapa
                                        // hari, +1 hari saja akan memicu pengingat berulang tiap menit.
                                        let mut next = r.remind_at + step;
                                        while next <= now_local {
                                            next += step;
                                        }
                                        let _ = sk_db::repo::reminder::update_reminder_time(&pool, r.id, next).await;
                                    }
                                    None => {
                                        let _ = sk_db::repo::reminder::deactivate_reminder(&pool, r.id).await;
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            error!("Reminder job error: {}", e);
                        }
                    }
                }
            }
        }
    });
}
