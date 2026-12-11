//! SSH alias menu callbacks, rendering, and /ssh_add command.

use sk_infra::ssh::SshConfig;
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
    if data == "menu_ssh" {
        let _ = bot.answer_callback_query(qid).await;
        show_ssh_menu(bot, chat_id, message_id, state).await;
        return true;
    }

    if let Some(alias) = data.strip_prefix("ssh_delc_") {
        let _ = bot.answer_callback_query(qid).await;
        if !is_admin(state, user_id) {
            safe_edit(
                bot,
                chat_id,
                message_id,
                "Error: Hanya admin yang boleh menghapus alias SSH.",
                None,
                Some(InlineKeyboardMarkup::new(vec![back_row()])),
            )
            .await;
            return true;
        }
        let markup = InlineKeyboardMarkup::new(vec![vec![
            btn("Confirm", format!("ssh_delok_{alias}")),
            btn("Cancel", "menu_ssh"),
        ]]);
        safe_edit(
            bot,
            chat_id,
            message_id,
            &format!("Hapus alias SSH '{alias}'?\nMonitoring dan jadwal maintenance untuk alias ini ikut dihapus."),
            None,
            Some(markup),
        )
        .await;
        return true;
    }

    if let Some(alias) = data.strip_prefix("ssh_delok_") {
        if !is_admin(state, user_id) {
            crate::handlers::common::answer_admin_only(bot, qid).await;
            return true;
        }
        let ok = sk_db::repo::alias::remove_alias_cascade(&state.pool, alias)
            .await
            .unwrap_or(false);
        let _ = bot
            .answer_callback_query(qid)
            .text(if ok {
                "OK: Alias dihapus."
            } else {
                "Alias tidak ditemukan."
            })
            .await;
        show_ssh_menu(bot, chat_id, message_id, state).await;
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
    if matches!(command, "/ssh-add" | "/ssh_add") {
        ssh_add(bot, msg, state, trimmed, user_id).await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

async fn show_ssh_menu(bot: &Bot, chat_id: ChatId, message_id: MessageId, state: &BotState) {
    let aliases = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .unwrap_or_default();

    let mut text = String::from("SSH Aliases\n\n");
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    if aliases.is_empty() {
        text.push_str("Belum ada alias.\n");
    }
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for a in &aliases {
        text.push_str(&format!(
            "• {} — {}@{}:{}\n",
            a.alias, a.username, a.host, a.port
        ));
        // callback_data maksimal 64 byte ("ssh_delok_" = 10 byte)
        if a.alias.len() <= 50 {
            pair.push(btn(
                format!("Delete {}", short(&a.alias, 16)),
                format!("ssh_delc_{}", a.alias),
            ));
            if pair.len() == 2 {
                rows.push(std::mem::take(&mut pair));
            }
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(back_row());

    text.push_str("\nTambah (admin): /ssh_add <alias> <host> <port> <user> <password>\nJalankan perintah: /ssh <alias> <perintah>\nPesan /ssh_add otomatis dihapus supaya password tidak tersisa di chat.");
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

async fn ssh_add(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    trimmed: &str,
    user_id: &str,
) -> ResponseResult<()> {
    // Hapus pesan berisi password secepat mungkin (best effort).
    let _ = bot.delete_message(msg.chat.id, msg.id).await;

    if !is_admin(state, user_id) {
        bot.send_message(
            msg.chat.id,
            "Error: Hanya admin yang boleh menambah alias SSH.",
        )
        .await?;
        return Ok(());
    }

    let usage = "Format: /ssh_add <alias> <host> <port> <user> <password>";
    let parts: Vec<&str> = trimmed.splitn(6, ' ').collect();
    if parts.len() < 6 || parts[5].is_empty() {
        bot.send_message(msg.chat.id, usage).await?;
        return Ok(());
    }

    let alias = parts[1].trim().to_lowercase();
    let host = parts[2].trim();
    let port = parts[3].trim().parse::<i32>().unwrap_or(0);
    let username = parts[4].trim();
    let password = parts[5];

    if !sk_config::valid_alias(&alias)
        || host.is_empty()
        || host.len() > 255
        || !(1..=65535).contains(&port)
        || username.is_empty()
        || username.len() > 100
        || password.len() > 255
    {
        bot.send_message(
            msg.chat.id,
            format!("Error: Alias, host, port, user, atau password tidak valid.\n{usage}"),
        )
        .await?;
        return Ok(());
    }

    let cfg = SshConfig {
        host: host.to_string(),
        port,
        username: username.to_string(),
        password: password.to_string(),
        ready_timeout_ms: Some(15_000),
    };

    bot.send_message(
        msg.chat.id,
        format!("INFO: Menguji koneksi SSH ke {host}:{port}..."),
    )
    .await?;
    let info = match state.ssh.identify_linux_host(&cfg).await {
        Ok(info) => info,
        Err(e) => {
            bot.send_message(msg.chat.id, format!("Failed: Koneksi SSH gagal: {e}"))
                .await?;
            return Ok(());
        }
    };

    match sk_db::repo::alias::add_alias(&state.pool, &alias, host, port, username, password).await {
        Ok(true) => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "OK: Alias '{alias}' ditambahkan.\nOS: {}\nPackage manager: {}",
                    info.distribution, info.package_manager
                ),
            )
            .await?;
        }
        _ => {
            bot.send_message(
                msg.chat.id,
                "Failed: Alias sudah digunakan atau gagal disimpan.",
            )
            .await?;
        }
    }
    Ok(())
}
