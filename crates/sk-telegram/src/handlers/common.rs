use crate::state::BotState;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, MessageId, ParseMode};

pub async fn is_authorized(state: &BotState, user_id: &str) -> bool {
    if state.config.telegram.admin_user_ids.contains(user_id) {
        return true;
    }
    sk_db::repo::telegram::is_user_authorized(&state.pool, user_id)
        .await
        .unwrap_or(false)
}

pub fn is_admin(state: &BotState, user_id: &str) -> bool {
    state.config.telegram.admin_user_ids.contains(user_id)
}

pub async fn answer_admin_only(bot: &Bot, query_id: &str) {
    let _ = bot
        .answer_callback_query(query_id)
        .text("Error: Hanya admin.")
        .show_alert(true)
        .await;
}

pub async fn safe_edit(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    text: &str,
    parse_mode: Option<ParseMode>,
    markup: Option<InlineKeyboardMarkup>,
) {
    let mut req = bot.edit_message_text(chat_id, message_id, text);
    if let Some(pm) = parse_mode {
        req = req.parse_mode(pm);
    }
    if let Some(m) = markup.clone() {
        req = req.reply_markup(m);
    }
    if let Err(e) = req.await {
        let msg = e.to_string();
        if msg.contains("message is not modified") {
            return;
        }
        // Kirim ulang TANPA parse_mode: jika edit gagal karena entity Markdown tidak valid
        // (mis. output server mengandung ` atau _), mengirim ulang dengan parse_mode yang
        // sama hanya akan gagal lagi dan pesan hilang tanpa jejak.
        let mut fallback = bot.send_message(chat_id, text);
        if let Some(m) = markup {
            fallback = fallback.reply_markup(m);
        }
        if let Err(e2) = fallback.await {
            tracing::error!("safe_edit gagal mengirim fallback: {} (edit: {})", e2, msg);
        }
    }
}
