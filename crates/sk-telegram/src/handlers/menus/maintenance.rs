//! SSH maintenance menu callbacks, rendering, and /maint_set command.

use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::{is_admin, safe_edit},
    menus::ui::{back_row, btn, limit, short},
};
use crate::state::BotState;

mod commands;
pub(super) use commands::handle_text_command;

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
        "menu_maintenance" => {
            let _ = bot.answer_callback_query(qid).await;
            show_maintenance_menu(bot, chat_id, message_id, state).await;
            true
        }
        "mnt_tg" | "mnt_runq" | "mnt_run" if !is_admin(state, user_id) => {
            crate::handlers::common::answer_admin_only(bot, qid).await;
            true
        }
        "mnt_tg" => {
            let cfg = match sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool).await
            {
                Ok(c) => c,
                Err(e) => {
                    let _ = bot
                        .answer_callback_query(qid)
                        .text(format!("❌ {e}"))
                        .show_alert(true)
                        .await;
                    return true;
                }
            };
            if !cfg.enabled && cfg.aliases.is_empty() {
                let _ = bot
                    .answer_callback_query(qid)
                    .text("Pilih alias dulu: /maint_set <hari> <alias...>")
                    .show_alert(true)
                    .await;
                return true;
            }
            let updated = sk_jobs::ssh_maintenance::MaintenanceConfigDto {
                enabled: !cfg.enabled,
                aliases: cfg.aliases,
                interval_days: cfg.interval_days,
                last_run_at: None,
            };
            let text =
                match sk_jobs::ssh_maintenance::save_ssh_maintenance_config(&state.pool, &updated)
                    .await
                {
                    Ok(()) => (if updated.enabled {
                        "▶️ Jadwal diaktifkan."
                    } else {
                        "⏸ Jadwal dimatikan."
                    })
                    .to_string(),
                    Err(e) => format!("❌ {e}"),
                };
            let _ = bot.answer_callback_query(qid).text(text).await;
            show_maintenance_menu(bot, chat_id, message_id, state).await;
            true
        }
        "mnt_runq" => {
            let _ = bot.answer_callback_query(qid).await;
            let cfg = sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool).await;
            let aliases = cfg.map(|c| c.aliases).unwrap_or_default();
            if aliases.is_empty() {
                let markup = InlineKeyboardMarkup::new(vec![vec![btn(
                    "⬅️ Maintenance",
                    "menu_maintenance",
                )]]);
                safe_edit(
                    bot,
                    chat_id,
                    message_id,
                    "Belum ada alias terpilih.\nAtur dulu: /maint_set <hari> <alias1> [alias2 ...]",
                    None,
                    Some(markup),
                )
                .await;
                return true;
            }
            let markup = InlineKeyboardMarkup::new(vec![vec![
                btn("✅ Ya, jalankan", "mnt_run"),
                btn("❌ Batal", "menu_maintenance"),
            ]]);
            safe_edit(
                bot,
                chat_id,
                message_id,
                &format!("Jalankan upgrade paket sekarang di:\n{}\n\nProses ini mengubah paket di server dan bisa memakan waktu beberapa menit.", aliases.join(", ")),
                None,
                Some(markup),
            )
            .await;
            true
        }
        "mnt_run" => {
            let aliases = sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool)
                .await
                .map(|c| c.aliases)
                .unwrap_or_default();
            let text = if aliases.is_empty() {
                let _ = bot.answer_callback_query(qid).await;
                "Belum ada alias terpilih.".to_string()
            } else {
                match sk_jobs::ssh_maintenance::start_ssh_package_upgrade(
                    state.pool.clone(),
                    state.ssh.clone(),
                    aliases,
                )
                .await
                {
                    Ok(run_id) => {
                        let _ = bot
                            .answer_callback_query(qid)
                            .text("🚀 Maintenance dimulai.")
                            .await;
                        format!("🚀 Maintenance dimulai (run {run_id}).\nBuka menu Maintenance untuk melihat statusnya.")
                    }
                    Err(e) => {
                        let _ = bot.answer_callback_query(qid).await;
                        format!("❌ {e}")
                    }
                }
            };
            let markup =
                InlineKeyboardMarkup::new(vec![vec![btn("🛠 Lihat status", "menu_maintenance")]]);
            safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
            true
        }
        _ => false,
    }
}

fn run_icon(status: &str) -> &'static str {
    match status {
        "success" => "✅",
        "failed" => "❌",
        "running" => "⏳",
        _ => "🕒",
    }
}

async fn show_maintenance_menu(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) {
    let cfg = match sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool).await {
        Ok(c) => c,
        Err(e) => {
            let markup = InlineKeyboardMarkup::new(vec![back_row()]);
            safe_edit(
                bot,
                chat_id,
                message_id,
                &limit(&format!("🛠 Maintenance\n\n❌ {e}")),
                None,
                Some(markup),
            )
            .await;
            return;
        }
    };
    let runs = sk_db::repo::maintenance::get_runs(&state.pool, None, 6)
        .await
        .unwrap_or_default();

    let mut text =
        format!(
        "🛠 Maintenance SSH (upgrade paket)\n\nJadwal: {} — tiap {} hari pukul 03:00\nAlias: {}\n",
        if cfg.enabled { "aktif" } else { "nonaktif" },
        cfg.interval_days,
        if cfg.aliases.is_empty() { "-".to_string() } else { cfg.aliases.join(", ") }
    );
    if runs.is_empty() {
        text.push_str("\nBelum ada riwayat run.\n");
    } else {
        text.push_str("\nRiwayat terakhir:\n");
        for r in &runs {
            let when = r
                .started_at
                .map(|t| t.format("%d %b %H:%M").to_string())
                .unwrap_or_else(|| "-".to_string());
            text.push_str(&format!(
                "{} {} — {} ({})\n",
                run_icon(&r.status),
                short(&r.alias, 24),
                r.status,
                when
            ));
        }
    }
    text.push_str(
        "\nAtur (admin): /maint_set <hari> <alias1> [alias2 ...]\nContoh: /maint_set 7 web1 db1",
    );

    let markup = InlineKeyboardMarkup::new(vec![
        vec![
            btn(
                if cfg.enabled {
                    "⏸ Matikan jadwal"
                } else {
                    "▶️ Aktifkan jadwal"
                },
                "mnt_tg",
            ),
            btn("🚀 Jalankan sekarang", "mnt_runq"),
        ],
        vec![btn("🔄 Refresh", "menu_maintenance")],
        back_row(),
    ]);
    safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
}
