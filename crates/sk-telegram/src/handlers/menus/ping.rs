//! Ping menu callbacks, rendering, and /ping_add command.

use sk_infra::ping::PingChecker;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::{is_admin, safe_edit},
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
    match data {
        "menu_ping" | "ping_refresh" => {
            let _ = bot.answer_callback_query(qid).await;
            show_ping_menu(bot, chat_id, message_id, state).await;
            return true;
        }
        "ping_check" => {
            let _ = bot
                .answer_callback_query(qid)
                .text("INFO: Mengecek semua target...")
                .await;
            if let Ok(targets) = sk_db::repo::ping::get_targets(&state.pool).await {
                for target in targets {
                    let result = state
                        .ping
                        .check_target(&target.r#type, &target.target)
                        .await;
                    let _ = sk_db::repo::ping::save_status(
                        &state.pool,
                        target.id,
                        result.is_up,
                        result.latency_ms,
                    )
                    .await;
                }
            }
            show_ping_menu(bot, chat_id, message_id, state).await;
            return true;
        }
        _ => {}
    }

    if let Some(id) = data
        .strip_prefix("ping_del_")
        .and_then(|s| s.parse::<i32>().ok())
    {
        if !is_admin(state, user_id) {
            crate::handlers::common::answer_admin_only(bot, qid).await;
            return true;
        }
        let ok = sk_db::repo::ping::remove_target(&state.pool, id)
            .await
            .unwrap_or(false);
        let _ = bot
            .answer_callback_query(qid)
            .text(if ok {
                "OK: Target dihapus."
            } else {
                "Target tidak ditemukan."
            })
            .await;
        show_ping_menu(bot, chat_id, message_id, state).await;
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
    if matches!(command, "/ping-target" | "/ping_add") {
        ping_add(bot, msg, state, trimmed, user_id).await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

async fn show_ping_menu(bot: &Bot, chat_id: ChatId, message_id: MessageId, state: &BotState) {
    let targets = sk_db::repo::ping::get_targets(&state.pool)
        .await
        .unwrap_or_default();

    let mut text = String::from("Ping Targets\n\n");
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    rows.push(vec![btn("Check now", "ping_check")]);

    if targets.is_empty() {
        text.push_str("Belum ada target.\n");
    }
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for t in &targets {
        let latest = sk_db::repo::ping::get_latest_status(&state.pool, t.id)
            .await
            .ok()
            .flatten();
        let line = match latest {
            Some(s) if s.is_up == 1 => match s.latency_ms {
                Some(ms) => format!("UP {} — {} ms\n", short(&t.name, 40), ms),
                None => format!("UP {} — up\n", short(&t.name, 40)),
            },
            Some(_) => format!("DOWN {} — down\n", short(&t.name, 40)),
            None => format!("UNKNOWN {} — belum dicek\n", short(&t.name, 40)),
        };
        text.push_str(&line);
        pair.push(btn(
            format!("Delete {}", short(&t.name, 18)),
            format!("ping_del_{}", t.id),
        ));
        if pair.len() == 2 {
            rows.push(std::mem::take(&mut pair));
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(back_row());

    text.push_str("\nTambah target (admin):\n/ping_add <http|ip> <nama> <target>\nContoh: /ping_add http Blog https://blog.example.com");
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

async fn ping_add(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    trimmed: &str,
    user_id: &str,
) -> ResponseResult<()> {
    if !is_admin(state, user_id) {
        bot.send_message(
            msg.chat.id,
            "Error: Hanya admin yang boleh menambah target.",
        )
        .await?;
        return Ok(());
    }
    let usage = "Format: /ping_add <http|ip> <nama> <target>\nContoh: /ping_add http Blog https://blog.example.com";
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    if tokens.len() < 4 {
        bot.send_message(msg.chat.id, usage).await?;
        return Ok(());
    }
    let target_type = tokens[1].to_lowercase();
    let target = tokens[tokens.len() - 1];
    let name = tokens[2..tokens.len() - 1].join(" ");

    if target_type != "http" && target_type != "ip" {
        bot.send_message(
            msg.chat.id,
            format!("Tipe harus 'http' atau 'ip'.\n{usage}"),
        )
        .await?;
        return Ok(());
    }
    if let Some(err) = PingChecker::validate_input(&name, &target_type, target) {
        bot.send_message(msg.chat.id, format!("Error: {err}"))
            .await?;
        return Ok(());
    }

    match sk_db::repo::ping::add_target(&state.pool, &name, &target_type, target).await {
        Ok(id) => {
            let r = state.ping.check_target(&target_type, target).await;
            let _ = sk_db::repo::ping::save_status(&state.pool, id, r.is_up, r.latency_ms).await;
            let status = if r.is_up {
                match r.latency_ms {
                    Some(ms) => format!("UP ({ms} ms)"),
                    None => "UP".to_string(),
                }
            } else {
                "DOWN".to_string()
            };
            bot.send_message(
                msg.chat.id,
                format!("OK: Target ditambahkan: {name}\n{status}"),
            )
            .await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("Failed: Gagal menyimpan target: {e}"))
                .await?;
        }
    }
    Ok(())
}
