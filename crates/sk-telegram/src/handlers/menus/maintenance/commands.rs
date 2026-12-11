//! SSH maintenance text command handling.

use teloxide::prelude::*;

use crate::handlers::common::is_admin;
use crate::state::BotState;

pub async fn handle_text_command(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    trimmed: &str,
    command: &str,
    user_id: &str,
) -> ResponseResult<bool> {
    if !matches!(command, "/maintenance-set" | "/maint_set") {
        return Ok(false);
    }
    let rest = trimmed
        .split_once(char::is_whitespace)
        .map(|(_, rest)| rest)
        .unwrap_or("")
        .trim();
    maint_set(bot, msg, state, rest, user_id).await?;
    Ok(true)
}

pub(super) async fn maint_set(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    rest: &str,
    user_id: &str,
) -> ResponseResult<()> {
    if !is_admin(state, user_id) {
        bot.send_message(
            msg.chat.id,
            "Error: Hanya admin yang boleh mengatur maintenance.",
        )
        .await?;
        return Ok(());
    }
    let usage = "Format: /maint_set <hari> <alias1> [alias2 ...]\nContoh: /maint_set 7 web1 db1";
    let mut it = rest.split_whitespace();
    let days = it
        .next()
        .and_then(|d| d.parse::<i32>().ok())
        .filter(|d| (1..=365).contains(d));
    let mut aliases: Vec<String> = Vec::new();
    for a in it {
        let a = a.to_lowercase();
        if !aliases.contains(&a) {
            aliases.push(a);
        }
    }
    let Some(days) = days else {
        bot.send_message(
            msg.chat.id,
            format!("Error: Jumlah hari harus 1-365.\n{usage}"),
        )
        .await?;
        return Ok(());
    };
    if aliases.is_empty() || aliases.len() > 20 {
        bot.send_message(msg.chat.id, format!("Error: Pilih 1-20 alias.\n{usage}"))
            .await?;
        return Ok(());
    }

    let known: Vec<String> = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|a| a.alias.to_lowercase())
        .collect();
    if let Some(bad) = aliases.iter().find(|a| !known.contains(a)) {
        bot.send_message(
            msg.chat.id,
            format!("Error: Alias '{bad}' tidak terdaftar."),
        )
        .await?;
        return Ok(());
    }

    let enabled = sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool)
        .await
        .map(|c| c.enabled)
        .unwrap_or(false);
    let dto = sk_jobs::ssh_maintenance::MaintenanceConfigDto {
        enabled,
        aliases: aliases.clone(),
        interval_days: days,
        last_run_at: None,
    };
    match sk_jobs::ssh_maintenance::save_ssh_maintenance_config(&state.pool, &dto).await {
        Ok(()) => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "OK: Maintenance diatur: tiap {days} hari untuk {}.\nJadwal saat ini {} (ubah lewat menu Maintenance).",
                    aliases.join(", "),
                    if enabled { "aktif" } else { "nonaktif" }
                ),
            )
            .await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("Failed: {e}"))
                .await?;
        }
    }
    Ok(())
}
