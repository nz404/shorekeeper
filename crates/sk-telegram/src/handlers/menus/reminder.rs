//! Reminder menu callbacks and rendering.

use sk_jobs::reminder::format_waktu;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::safe_edit,
    menus::ui::{back_row, btn, short},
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
    if data == "menu_reminder" {
        let _ = bot.answer_callback_query(qid).await;
        show_reminder_menu(bot, chat_id, message_id, state, user_id).await;
        return true;
    }

    if let Some(id) = data
        .strip_prefix("rem_del_")
        .and_then(|s| s.parse::<i32>().ok())
    {
        let uid: i64 = user_id.parse().unwrap_or(0);
        let ok = sk_db::repo::reminder::delete_reminder(&state.pool, id, uid)
            .await
            .unwrap_or(false);
        let _ = bot
            .answer_callback_query(qid)
            .text(if ok {
                "OK: Reminder dihapus."
            } else {
                "Reminder tidak ditemukan."
            })
            .await;
        show_reminder_menu(bot, chat_id, message_id, state, user_id).await;
        return true;
    }

    false
}

async fn show_reminder_menu(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
    user_id: &str,
) {
    let uid: i64 = user_id.parse().unwrap_or(0);
    let reminders = sk_db::repo::reminder::get_active_reminders(&state.pool, uid)
        .await
        .unwrap_or_default();

    let mut text = String::from("Reminders\n\n");
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    if reminders.is_empty() {
        text.push_str("Belum ada reminder.\n");
    }
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for r in reminders.iter().take(20) {
        let repeat = match r.repeat_type.as_str() {
            "daily" => " (harian)",
            "weekly" => " (mingguan)",
            _ => "",
        };
        text.push_str(&format!(
            "#{} {} — {}{}\n",
            r.id,
            format_waktu(&r.remind_at),
            short(&r.message, 60),
            repeat
        ));
        pair.push(btn(
            format!("Delete #{}", r.id),
            format!("rem_del_{}", r.id),
        ));
        if pair.len() == 3 {
            rows.push(std::mem::take(&mut pair));
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(back_row());

    text.push_str("\nTambah reminder: ketik langsung, contoh\n\"ingatkan cek backup jam 10 malam\"\n\"ingatkan bayar listrik 5 desember\"");
    let text = sk_config::truncate_utf8(&text, 3800).to_string();
    safe_edit(
        bot,
        chat_id,
        message_id,
        &text,
        None,
        Some(InlineKeyboardMarkup::new(rows)),
    )
    .await;
}
