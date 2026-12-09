use teloxide::prelude::*;
use tracing::error;

use sk_ai::client::ChatMessage;
use sk_ai::persona::shorekeeper_prompt;
use sk_infra::ssh::{is_dangerous_command, SshConfig};
use sk_jobs::legacy_markdown;
use sk_jobs::monitor::build_full_report;
use sk_jobs::reminder::{format_waktu, parse_reminder_text};
use sk_jobs::reporter::split_telegram_message;

use crate::handlers::common::is_authorized;
use crate::keyboards::help_menu;
use crate::state::BotState;

pub async fn handle_text(bot: Bot, msg: Message, state: BotState) -> ResponseResult<()> {
    let Some(text) = msg.text() else {
        return Ok(());
    };

    let user_id_str = msg
        .from
        .as_ref()
        .map(|u| u.id.0.to_string())
        .unwrap_or_default();
    let user_id_i64 = msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0);

    if !is_authorized(&state, &user_id_str).await {
        bot.send_message(
            msg.chat.id,
            "⛔ Maaf, kamu tidak memiliki akses ke Shorekeeper.",
        )
        .await?;
        return Ok(());
    }

    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();

    if lower == "/start" || lower == "/help" || lower == "menu" || lower == "/menu" {
        let intro = format!(
            "✨ *Shorekeeper (SK)* — Asisten Infrastruktur Kak {}\n\nSilakan pilih menu di bawah atau langsung chat dengan SK.",
            state.config.admin_name
        );
        bot.send_message(msg.chat.id, intro)
            .parse_mode(legacy_markdown())
            .reply_markup(help_menu())
            .await?;
        return Ok(());
    }

    if lower == "/status"
        || lower == "/monitor"
        || lower == "check servers"
        || lower == "cek server"
        || lower == "monitor"
    {
        let _ = bot
            .send_message(msg.chat.id, "🔍 Mengecek semua server...")
            .await;
        let report = build_full_report(&state.pool, &state.ssh, &state.config).await;
        for part in split_telegram_message(&report, 3900) {
            let _ = bot
                .send_message(msg.chat.id, part)
                .parse_mode(legacy_markdown())
                .await;
        }
        return Ok(());
    }

    if lower.starts_with("/ssh ") || lower.starts_with("ssh ") {
        let rest = if lower.starts_with("/ssh ") {
            trimmed[5..].trim()
        } else {
            trimmed[4..].trim()
        };
        let mut parts = rest.splitn(2, ' ');
        let alias = parts.next().unwrap_or("").trim();
        let cmd = parts.next().unwrap_or("").trim();

        if alias.is_empty() || cmd.is_empty() {
            bot.send_message(msg.chat.id, "Format: `/ssh <alias> <perintah>`")
                .parse_mode(legacy_markdown())
                .await?;
            return Ok(());
        }

        if is_dangerous_command(cmd) {
            let _ = sk_db::repo::security::log_ssh_command(
                &state.pool,
                &user_id_str,
                "telegram",
                alias,
                cmd,
                "blocked",
                0,
            )
            .await;
            bot.send_message(
                msg.chat.id,
                "⛔ Perintah berisiko tinggi diblokir (rm -rf /, mkfs, dd, shutdown, reboot, dll). Jalankan manual lewat SSH jika memang disengaja.",
            )
            .await?;
            return Ok(());
        }

        match sk_db::repo::alias::get_alias(&state.pool, alias).await {
            Ok(Some(server)) => {
                let cfg =
                    SshConfig::from_server_alias(&server, Some(state.config.ssh.cmd_timeout_ms));
                match state
                    .ssh
                    .run_raw_ssh(&cfg, cmd, state.config.ssh.cmd_timeout_ms)
                    .await
                {
                    Ok(out) => {
                        let _ = sk_db::repo::security::log_ssh_command(
                            &state.pool,
                            &user_id_str,
                            "telegram",
                            alias,
                            cmd,
                            "completed",
                            out.len() as i32,
                        )
                        .await;
                        let snippet = sk_config::truncate_utf8(&out, 3500);
                        bot.send_message(
                            msg.chat.id,
                            format!("🖥️ *{}*:\n```\n{}\n```", alias, snippet),
                        )
                        .parse_mode(legacy_markdown())
                        .await?;
                    }
                    Err(e) => {
                        let _ = sk_db::repo::security::log_ssh_command(
                            &state.pool,
                            &user_id_str,
                            "telegram",
                            alias,
                            cmd,
                            "failed",
                            0,
                        )
                        .await;
                        bot.send_message(msg.chat.id, format!("❌ SSH Error: {}", e))
                            .await?;
                    }
                }
            }
            Ok(None) => {
                bot.send_message(
                    msg.chat.id,
                    format!("❌ Alias `{}` tidak ditemukan.", alias),
                )
                .parse_mode(legacy_markdown())
                .await?;
            }
            Err(e) => {
                bot.send_message(msg.chat.id, format!("❌ Database error: {}", e))
                    .await?;
            }
        }
        return Ok(());
    }

    if lower.starts_with("ingatkan ") || lower.starts_with("remind ") {
        let tz: chrono_tz::Tz = state
            .config
            .timezone
            .parse()
            .unwrap_or(chrono_tz::Asia::Jakarta);
        let parsed = parse_reminder_text(trimmed, &tz);
        if !parsed.valid {
            bot.send_message(
                msg.chat.id,
                parsed
                    .error
                    .unwrap_or_else(|| "Format reminder tidak valid.".to_string()),
            )
            .parse_mode(legacy_markdown())
            .await?;
            return Ok(());
        }

        match sk_db::repo::reminder::add_reminder(
            &state.pool,
            user_id_i64,
            &parsed.message,
            parsed.remind_at,
            &parsed.repeat_type,
        )
        .await
        {
            Ok(_) => {
                bot.send_message(
                    msg.chat.id,
                    format!(
                        "✅ Pengingat disimpan!\n📌 {}\n⏰ {}",
                        parsed.message,
                        format_waktu(&parsed.remind_at)
                    ),
                )
                .await?;
            }
            Err(e) => {
                bot.send_message(msg.chat.id, format!("❌ Gagal menyimpan pengingat: {}", e))
                    .await?;
            }
        }
        return Ok(());
    }

    // Perintah menu: /ping_add, /ssh_add
    if crate::handlers::menus::handle_text_command(
        &bot,
        &msg,
        &state,
        trimmed,
        &lower,
        &user_id_str,
    )
    .await?
    {
        return Ok(());
    }

    // Default: chat dengan AI
    let history = sk_db::repo::chat::get_chat_context(&state.pool, user_id_i64)
        .await
        .unwrap_or_default();

    let mut messages = vec![ChatMessage {
        role: "system".to_string(),
        content: shorekeeper_prompt(&state.config.admin_name),
    }];

    for h in history {
        messages.push(ChatMessage {
            role: h.role,
            content: h.message,
        });
    }
    messages.push(ChatMessage {
        role: "user".to_string(),
        content: trimmed.to_string(),
    });

    match state.ai.chat_completion(&state.pool, &messages, 1024).await {
        Ok(reply) => {
            let _ = sk_db::repo::chat::save_chat(&state.pool, user_id_i64, "user", trimmed).await;
            let _ =
                sk_db::repo::chat::save_chat(&state.pool, user_id_i64, "assistant", &reply).await;

            for part in split_telegram_message(&reply, 3900) {
                let _ = bot.send_message(msg.chat.id, part).await;
            }
        }
        Err(e) => {
            error!("AI chat error: {}", e);
            bot.send_message(
                msg.chat.id,
                format!("⚠️ SK tidak dapat merespons AI: {}", e),
            )
            .await?;
        }
    }

    Ok(())
}
