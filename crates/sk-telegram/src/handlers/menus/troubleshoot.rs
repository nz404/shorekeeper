//! Troubleshooting menu callbacks and log analysis flow.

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
    _user_id: &str,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) -> bool {
    match data {
        "menu_troubleshoot" => {
            let _ = bot.answer_callback_query(qid).await;
            show_troubleshoot_menu(bot, chat_id, message_id, state).await;
            true
        }
        "tr_all" => {
            let _ = bot.answer_callback_query(qid).await;
            run_troubleshoot(bot, chat_id, message_id, state, None).await;
            true
        }
        _ => {
            if let Some(idx) = data
                .strip_prefix("tr_")
                .and_then(|s| s.parse::<usize>().ok())
            {
                let _ = bot.answer_callback_query(qid).await;
                run_troubleshoot(bot, chat_id, message_id, state, Some(idx)).await;
                true
            } else {
                false
            }
        }
    }
}

async fn show_troubleshoot_menu(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) {
    let aliases = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .unwrap_or_default();
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    if !aliases.is_empty() {
        rows.push(vec![btn("🔍 Semua server", "tr_all")]);
    }
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for (i, a) in aliases.iter().enumerate() {
        pair.push(btn(format!("🖥 {}", short(&a.alias, 18)), format!("tr_{i}")));
        if pair.len() == 2 {
            rows.push(std::mem::take(&mut pair));
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(back_row());

    let text = if aliases.is_empty() {
        "🛠 Troubleshoot\n\nBelum ada alias SSH. Tambahkan lewat menu Alias SSH (/ssh_add)."
    } else {
        "🛠 Troubleshoot\n\nPilih server untuk dianalisis. SK mengumpulkan log error/warning 24 jam terakhir lalu meminta AI merangkum masalahnya (bisa memakan sekitar satu menit)."
    };
    safe_edit(
        bot,
        chat_id,
        message_id,
        text,
        None,
        Some(InlineKeyboardMarkup::new(rows)),
    )
    .await;
}

async fn run_troubleshoot(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
    target: Option<usize>,
) {
    let aliases = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .unwrap_or_default();
    let selected: Vec<_> = match target {
        Some(idx) => aliases.into_iter().nth(idx).into_iter().collect(),
        None => aliases.into_iter().take(10).collect(),
    };
    let back = InlineKeyboardMarkup::new(vec![vec![btn("⬅️ Troubleshoot", "menu_troubleshoot")]]);
    if selected.is_empty() {
        safe_edit(
            bot,
            chat_id,
            message_id,
            "❌ Server tidak ditemukan.",
            None,
            Some(back),
        )
        .await;
        return;
    }

    safe_edit(
        bot,
        chat_id,
        message_id,
        &format!("⏳ Mengumpulkan log dari {} server...", selected.len()),
        None,
        None,
    )
    .await;

    // Berurutan: tiap server memakai beberapa koneksi SSH, jangan membanjiri jaringan.
    let mut logs = Vec::with_capacity(selected.len());
    for server in &selected {
        logs.push(sk_jobs::log_aggregator::collect_server_logs(&state.ssh, server).await);
    }

    let analysis = sk_jobs::log_aggregator::analyze_logs_with_ai(
        &state.ai,
        &state.pool,
        &state.config.admin_name,
        &logs,
    )
    .await;

    let parts = sk_jobs::reporter::split_telegram_message(&analysis, 3900);
    let mut iter = parts.iter();
    let first = iter
        .next()
        .map(|s| s.as_str())
        .unwrap_or("(tidak ada hasil)");
    let last_markup = if parts.len() <= 1 {
        Some(back.clone())
    } else {
        None
    };
    safe_edit(bot, chat_id, message_id, first, None, last_markup).await;
    let remaining: Vec<&String> = iter.collect();
    for (i, part) in remaining.iter().enumerate() {
        let mut req = bot.send_message(chat_id, part.as_str());
        if i + 1 == remaining.len() {
            req = req.reply_markup(back.clone());
        }
        let _ = req.await;
    }
}
