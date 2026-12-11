//! SNMP menu callbacks and rendering.

use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::{is_admin, safe_edit},
    menus::ui::{back_row, btn, limit, short},
};
use crate::state::BotState;

pub(super) async fn handle_callback(
    bot: &Bot,
    qid: &str,
    data: &str,
    user_id: &str,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) -> bool {
    if data == "menu_snmp" {
        let _ = bot.answer_callback_query(qid).await;
        show_snmp_menu(bot, chat_id, message_id, state).await;
        return true;
    }
    if let Some(id) = data
        .strip_prefix("snmp_tg_")
        .and_then(|s| s.parse::<i32>().ok())
    {
        if !is_admin(state, user_id) {
            crate::handlers::common::answer_admin_only(bot, qid).await;
            return true;
        }
        let msg = match sk_db::repo::snmp::get_snmp_device_by_id(&state.pool, id).await {
            Ok(Some(d)) => {
                let enable = d.monitor_enabled != 1;
                match sk_db::repo::snmp::set_snmp_device_monitoring(&state.pool, id, enable).await {
                    Ok(()) => {
                        if enable {
                            "OK: Monitor dilanjutkan."
                        } else {
                            "OK: Monitor dijeda."
                        }
                    }
                    Err(_) => "Failed: Gagal mengubah monitor.",
                }
            }
            _ => "Perangkat tidak ditemukan.",
        };
        let _ = bot.answer_callback_query(qid).text(msg).await;
        show_snmp_menu(bot, chat_id, message_id, state).await;
        return true;
    }
    false
}

async fn show_snmp_menu(bot: &Bot, chat_id: ChatId, message_id: MessageId, state: &BotState) {
    let devices = sk_db::repo::snmp::get_snmp_devices(&state.pool)
        .await
        .unwrap_or_default();

    let mut text = String::from("SNMP\n\n");
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    if devices.is_empty() {
        text.push_str(
            "Belum ada perangkat. Tambahkan lewat dashboard web (butuh community/kredensial).\n",
        );
    }
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for d in &devices {
        let status = if d.status == "up" { "UP" } else { "DOWN" };
        let paused = if d.monitor_enabled == 1 {
            ""
        } else {
            " PAUSED"
        };
        let cpu = d
            .cpu_percent
            .map(|v| format!("CPU {v}%"))
            .unwrap_or_else(|| "CPU -".to_string());
        let mem = d
            .memory_percent
            .map(|v| format!("RAM {v}%"))
            .unwrap_or_else(|| "RAM -".to_string());
        text.push_str(&format!(
            "{} {}{} — {} {} RX {} TX {}\n",
            status,
            short(&d.alias, 24),
            paused,
            cpu,
            mem,
            d.rx_rate,
            d.tx_rate
        ));
        if let Some(err) = d.last_error.as_deref().filter(|_| d.status != "up") {
            text.push_str(&format!("   WARNING: {}\n", short(err, 80)));
        }
        pair.push(btn(
            format!(
                "{} {}",
                if d.monitor_enabled == 1 {
                    "Pause"
                } else {
                    "Resume"
                },
                short(&d.alias, 14)
            ),
            format!("snmp_tg_{}", d.id),
        ));
        if pair.len() == 2 {
            rows.push(std::mem::take(&mut pair));
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(vec![btn("Refresh", "menu_snmp")]);
    rows.push(back_row());
    text.push_str("\nTombol alias = jeda/lanjutkan monitor (admin).");
    safe_edit(
        bot,
        chat_id,
        message_id,
        &limit(&text),
        None,
        Some(InlineKeyboardMarkup::new(rows)),
    )
    .await;
}
