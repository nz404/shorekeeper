//! Report schedule menu callbacks and /jadwal command.

use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::{is_admin, safe_edit},
    menus::ui::{back_row, btn},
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
    if data == "menu_report" {
        let _ = bot.answer_callback_query(qid).await;
        show_report_menu(bot, chat_id, message_id, state).await;
        return true;
    }

    if let Some(session) = data.strip_prefix("rep_tg_") {
        if !is_admin(state, user_id) {
            crate::handlers::common::answer_admin_only(bot, qid).await;
            return true;
        }
        if session != "pagi" && session != "malam" {
            let _ = bot.answer_callback_query(qid).await;
            return true;
        }
        let enabled = {
            let mut schedules = state.report_schedules.write().await;
            let target = if session == "pagi" {
                &mut schedules.pagi
            } else {
                &mut schedules.malam
            };
            target.enabled = !target.enabled;
            target.enabled
        };
        let _ = sk_db::repo::settings::set_setting(
            &state.pool,
            &format!("report_{session}_enabled"),
            if enabled { "true" } else { "false" },
        )
        .await;
        let _ = bot
            .answer_callback_query(qid)
            .text(if enabled {
                "Laporan diaktifkan."
            } else {
                "Laporan dinonaktifkan."
            })
            .await;
        show_report_menu(bot, chat_id, message_id, state).await;
        return true;
    }

    false
}

pub(super) async fn handle_text_command(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    trimmed: &str,
    command: &str,
    user_id: &str,
) -> ResponseResult<bool> {
    if !matches!(command, "/schedule" | "/jadwal") {
        return Ok(false);
    }

    let rest = trimmed
        .split_once(char::is_whitespace)
        .map(|(_, rest)| rest)
        .unwrap_or("")
        .trim();
    if !is_admin(state, user_id) {
        bot.send_message(
            msg.chat.id,
            "Error: Hanya admin yang boleh mengubah jadwal laporan.",
        )
        .await?;
        return Ok(true);
    }
    let usage = "Format: /jadwal <pagi|malam> <HH:MM>\nContoh: /jadwal pagi 08:30";
    let mut it = rest.split_whitespace();
    let (Some(session), Some(time)) = (it.next(), it.next()) else {
        bot.send_message(msg.chat.id, usage).await?;
        return Ok(true);
    };
    let session = session.to_lowercase();
    let parsed = time
        .split_once(':')
        .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)))
        .filter(|(h, m)| *h <= 23 && *m <= 59);
    let (Some((hour, minute)), true) = (parsed, session == "pagi" || session == "malam") else {
        bot.send_message(
            msg.chat.id,
            format!("Error: Sesi atau jam tidak valid.\n{usage}"),
        )
        .await?;
        return Ok(true);
    };
    {
        let mut schedules = state.report_schedules.write().await;
        let target = if session == "pagi" {
            &mut schedules.pagi
        } else {
            &mut schedules.malam
        };
        target.hour = hour;
        target.minute = minute;
    }
    let _ = sk_db::repo::settings::set_setting(
        &state.pool,
        &format!("report_{session}"),
        &format!("{hour:02}:{minute:02}"),
    )
    .await;
    bot.send_message(
        msg.chat.id,
        format!("OK: Laporan {session} diatur ke {hour:02}:{minute:02}."),
    )
    .await?;
    Ok(true)
}

async fn show_report_menu(bot: &Bot, chat_id: ChatId, message_id: MessageId, state: &BotState) {
    let (pagi, malam) = {
        let r = state.report_schedules.read().await;
        (r.pagi.clone(), r.malam.clone())
    };
    let label = |on: bool| if on { "aktif" } else { "nonaktif" };
    let text = format!(
        "Report Schedule\n\nMorning: {:02}:{:02} ({})\nEvening: {:02}:{:02} ({})\n\nUbah jam (admin): /jadwal <pagi|malam> <HH:MM>\nContoh: /jadwal pagi 08:30",
        pagi.hour, pagi.minute, label(pagi.enabled), malam.hour, malam.minute, label(malam.enabled)
    );
    let markup = InlineKeyboardMarkup::new(vec![
        vec![
            btn(
                if pagi.enabled {
                    "Disable morning"
                } else {
                    "Enable morning"
                },
                "rep_tg_pagi",
            ),
            btn(
                if malam.enabled {
                    "Disable evening"
                } else {
                    "Enable evening"
                },
                "rep_tg_malam",
            ),
        ],
        back_row(),
    ]);
    safe_edit(bot, chat_id, message_id, &text, None, Some(markup)).await;
}
