//! Notes menu callbacks, rendering, and note commands.

use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::safe_edit,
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
    if data == "menu_notes" {
        let _ = bot.answer_callback_query(qid).await;
        show_notes_menu(bot, chat_id, message_id, state, user_id).await;
        return true;
    }

    if let Some(id) = data
        .strip_prefix("note_v_")
        .and_then(|s| s.parse::<i32>().ok())
    {
        let _ = bot.answer_callback_query(qid).await;
        let uid: i64 = user_id.parse().unwrap_or(0);
        match sk_db::repo::note::get_note_by_id(&state.pool, id, uid).await {
            Ok(Some(note)) => {
                let text = limit(&format!(
                    "Notes #{} — {}\nTag: {}\n\n{}",
                    note.id, note.title, note.tag, note.content
                ));
                let markup = InlineKeyboardMarkup::new(vec![vec![
                    btn("Delete", format!("note_del_{}", note.id)),
                    btn("Back", "menu_notes"),
                ]]);
                safe_edit(bot, chat_id, message_id, &text, None, Some(markup)).await;
            }
            _ => show_notes_menu(bot, chat_id, message_id, state, user_id).await,
        }
        return true;
    }

    if let Some(id) = data
        .strip_prefix("note_del_")
        .and_then(|s| s.parse::<i32>().ok())
    {
        let uid: i64 = user_id.parse().unwrap_or(0);
        let ok = sk_db::repo::note::delete_note(&state.pool, id, uid)
            .await
            .unwrap_or(false);
        let _ = bot
            .answer_callback_query(qid)
            .text(if ok {
                "OK: Catatan dihapus."
            } else {
                "Catatan tidak ditemukan."
            })
            .await;
        show_notes_menu(bot, chat_id, message_id, state, user_id).await;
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
    let rest = trimmed
        .split_once(char::is_whitespace)
        .map(|(_, rest)| rest)
        .unwrap_or("")
        .trim();
    let uid: i64 = user_id.parse().unwrap_or(0);

    match command {
        "/note" => {
            let usage =
                "Format: /note <judul> | <isi>\nContoh: /note Password router | admin / 12345";
            let Some((title, content)) = rest.split_once('|') else {
                bot.send_message(msg.chat.id, usage).await?;
                return Ok(true);
            };
            let (title, content) = (title.trim(), content.trim());
            if title.is_empty() || content.is_empty() || title.len() > 200 {
                bot.send_message(
                    msg.chat.id,
                    format!("Judul dan isi wajib diisi (judul maks 200 karakter).\n{usage}"),
                )
                .await?;
                return Ok(true);
            }
            match sk_db::repo::note::add_note(&state.pool, uid, title, content, "general").await {
                Ok(id) => {
                    bot.send_message(msg.chat.id, format!("OK: Catatan #{id} disimpan."))
                        .await?
                }
                Err(e) => {
                    bot.send_message(msg.chat.id, format!("Failed: Gagal menyimpan catatan: {e}"))
                        .await?
                }
            };
            Ok(true)
        }
        "/note-find" | "/note_find" => {
            if rest.is_empty() {
                bot.send_message(msg.chat.id, "Format: /note_find <kata kunci>")
                    .await?;
                return Ok(true);
            }
            let notes = sk_db::repo::note::search_notes(&state.pool, uid, rest)
                .await
                .unwrap_or_default();
            let text = if notes.is_empty() {
                "Tidak ada catatan yang cocok.".to_string()
            } else {
                let mut text = format!("{} catatan ditemukan:\n\n", notes.len());
                for note in notes.iter().take(15) {
                    text.push_str(&format!(
                        "#{} [{}] {}\n",
                        note.id,
                        short(&note.tag, 12),
                        short(&note.title, 60)
                    ));
                }
                text.push_str("\nBuka lewat menu Notes.");
                text
            };
            bot.send_message(msg.chat.id, limit(&text)).await?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

async fn show_notes_menu(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
    user_id: &str,
) {
    let uid: i64 = user_id.parse().unwrap_or(0);
    let notes = sk_db::repo::note::get_notes(&state.pool, uid, None)
        .await
        .unwrap_or_default();

    let mut text = String::from("Notes\n\n");
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    if notes.is_empty() {
        text.push_str("Belum ada catatan.\n");
    }
    let mut group: Vec<InlineKeyboardButton> = Vec::new();
    for n in notes.iter().take(15) {
        text.push_str(&format!(
            "#{} [{}] {}\n",
            n.id,
            short(&n.tag, 12),
            short(&n.title, 50)
        ));
        group.push(btn(format!("#{}", n.id), format!("note_v_{}", n.id)));
        if group.len() == 4 {
            rows.push(std::mem::take(&mut group));
        }
    }
    if !group.is_empty() {
        rows.push(group);
    }
    rows.push(back_row());

    text.push_str("\nTambah: /note <judul> | <isi>\nCari: /note_find <kata>\nTekan nomor untuk membuka catatan.");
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
