use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

use sk_infra::ssh::SshConfig;
use sk_jobs::legacy_markdown;
use sk_jobs::monitor::build_full_report;
use sk_jobs::reporter::split_telegram_message;

use crate::handlers::common::{is_authorized, safe_edit};
use crate::keyboards::{back_button, help_menu};
use crate::state::BotState;

pub async fn handle_callback(bot: Bot, q: CallbackQuery, state: BotState) -> ResponseResult<()> {
    let user_id_str = q.from.id.0.to_string();
    if !is_authorized(&state, &user_id_str).await {
        let _ = bot
            .answer_callback_query(q.id)
            .text("⛔ Tidak memiliki akses.")
            .show_alert(true)
            .await;
        return Ok(());
    }

    let Some(data) = q.data.clone() else {
        let _ = bot.answer_callback_query(q.id).await;
        return Ok(());
    };

    let Some(msg) = q.message.as_ref() else {
        let _ = bot.answer_callback_query(q.id).await;
        return Ok(());
    };
    let chat_id = msg.chat().id;
    let message_id = msg.id();

    if data == "back_to_help" {
        let _ = bot.answer_callback_query(q.id).await;
        let intro = format!(
            "✨ *Shorekeeper (SK)* — Asisten Infrastruktur Kak {}\n\nSilakan pilih menu di bawah:",
            state.config.admin_name
        );
        safe_edit(
            &bot,
            chat_id,
            message_id,
            &intro,
            Some(legacy_markdown()),
            Some(help_menu()),
        )
        .await;
        return Ok(());
    }

    if data == "menu_monitor" || data == "mon_check" {
        let _ = bot
            .answer_callback_query(q.id)
            .text("🔍 Mengecek server...")
            .await;
        let report = build_full_report(&state.pool, &state.ssh, &state.config).await;
        let markup = InlineKeyboardMarkup::new(vec![
            vec![InlineKeyboardButton::callback("🔄 Refresh", "mon_check")],
            vec![InlineKeyboardButton::callback("⬅️ Kembali", "back_to_help")],
        ]);
        let parts = split_telegram_message(&report, 3900);
        if let Some(first) = parts.first() {
            // Bagian pertama menggantikan pesan menu (dengan tombol Refresh/Kembali).
            safe_edit(
                &bot,
                chat_id,
                message_id,
                first,
                Some(legacy_markdown()),
                Some(markup),
            )
            .await;
        }
        // Bagian berikutnya sebelumnya dibuang begitu saja; kirim sebagai pesan baru.
        for part in parts.iter().skip(1) {
            if bot
                .send_message(chat_id, part)
                .parse_mode(legacy_markdown())
                .await
                .is_err()
            {
                let _ = bot.send_message(chat_id, part).await;
            }
        }
        return Ok(());
    }

    if let Some(fix_id) = data.strip_prefix("autofix_approve_") {
        let fix = {
            let mut w = state.fix_store.write().await;
            w.remove(fix_id)
        };
        let Some(fix) = fix else {
            let _ = bot
                .answer_callback_query(q.id)
                .text("❌ Fix sudah kadaluarsa atau tidak ditemukan.")
                .await;
            return Ok(());
        };

        let _ = bot
            .answer_callback_query(q.id)
            .text("⚙️ SK mulai mengeksekusi perbaikan...")
            .await;
        safe_edit(
            &bot,
            chat_id,
            message_id,
            &format!(
                "⚙️ *SK sedang mengeksekusi perbaikan pada {}...*",
                fix.alias
            ),
            Some(legacy_markdown()),
            None,
        )
        .await;

        if let Ok(Some(server)) = sk_db::repo::alias::get_alias(&state.pool, &fix.alias).await {
            let cfg = SshConfig::from_server_alias(&server, Some(state.config.ssh.cmd_timeout_ms));
            let combined = fix.commands.join(" && ");
            let out = state
                .ssh
                .run_raw_ssh(&cfg, &combined, state.config.ssh.long_timeout_ms)
                .await
                .unwrap_or_else(|e| format!("Error: {}", e));
            let preview = sk_config::truncate_utf8(&out, 1000);
            safe_edit(
                &bot,
                chat_id,
                message_id,
                &format!(
                    "✅ *Perbaikan selesai — {}*\n\n```\n{}\n```",
                    fix.alias, preview
                ),
                Some(legacy_markdown()),
                None,
            )
            .await;
        } else {
            safe_edit(
                &bot,
                chat_id,
                message_id,
                &format!(
                    "❌ Alias SSH '{}' sudah tidak ada, perbaikan dibatalkan.",
                    fix.alias
                ),
                None,
                None,
            )
            .await;
        }
        return Ok(());
    }

    if let Some(fix_id) = data.strip_prefix("autofix_reject_") {
        {
            let mut w = state.fix_store.write().await;
            w.remove(fix_id);
        }
        let _ = bot
            .answer_callback_query(q.id)
            .text("Perbaikan dibatalkan.")
            .await;
        safe_edit(
            &bot,
            chat_id,
            message_id,
            &format!(
                "❌ Perbaikan dibatalkan oleh Kak {}.",
                state.config.admin_name
            ),
            None,
            None,
        )
        .await;
        return Ok(());
    }

    if crate::handlers::menus::handle_callback(
        &bot,
        &q.id,
        &data,
        &user_id_str,
        chat_id,
        message_id,
        &state,
    )
    .await
    {
        return Ok(());
    }

    let _ = bot.answer_callback_query(q.id).await;
    safe_edit(
        &bot,
        chat_id,
        message_id,
        "ℹ️ Silakan gunakan dashboard web atau perintah teks untuk fitur ini.",
        None,
        Some(back_button()),
    )
    .await;

    Ok(())
}
