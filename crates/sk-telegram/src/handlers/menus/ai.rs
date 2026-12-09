//! AI configuration menu callbacks and text commands.

use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::{is_admin, safe_edit},
    menus::ui::{back_row, btn, limit},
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
        "menu_ai" => {
            let _ = bot.answer_callback_query(qid).await;
            show_ai_menu(bot, chat_id, message_id, state).await;
            true
        }
        "ai_test" => {
            if !is_admin(state, user_id) {
                crate::handlers::common::answer_admin_only(bot, qid).await;
                return true;
            }
            let _ = bot
                .answer_callback_query(qid)
                .text("🧪 Menguji koneksi AI...")
                .await;
            let messages = vec![sk_ai::client::ChatMessage {
                role: "user".to_string(),
                content: "Balas dengan satu kata saja: OK".to_string(),
            }];
            let result = state.ai.chat_completion(&state.pool, &messages, 16).await;
            let text = match result {
                Ok(reply) => format!(
                    "✅ Koneksi AI berhasil.\nBalasan: {}",
                    crate::handlers::menus::ui::short(reply.trim(), 100)
                ),
                Err(e) => format!(
                    "❌ Koneksi AI gagal:\n{}",
                    crate::handlers::menus::ui::short(&e.to_string(), 600)
                ),
            };
            let markup = InlineKeyboardMarkup::new(vec![vec![btn("⬅️ Konfigurasi AI", "menu_ai")]]);
            safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
            true
        }
        _ => false,
    }
}

pub(super) async fn handle_text_command(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    trimmed: &str,
    command: &str,
    user_id: &str,
) -> ResponseResult<bool> {
    if !matches!(
        command,
        "/ai-model" | "/ai-key" | "/ai-provider" | "/ai_model" | "/ai_key" | "/ai_provider"
    ) {
        return Ok(false);
    }
    let rest = trimmed
        .split_once(char::is_whitespace)
        .map(|(_, rest)| rest)
        .unwrap_or("")
        .trim();
    ai_command(bot, msg, state, command, rest, user_id).await?;
    Ok(true)
}

async fn show_ai_menu(bot: &Bot, chat_id: ChatId, message_id: MessageId, state: &BotState) {
    let markup = InlineKeyboardMarkup::new(vec![
        vec![
            btn("🧪 Tes koneksi", "ai_test"),
            btn("🔄 Refresh", "menu_ai"),
        ],
        back_row(),
    ]);
    let providers = state.ai.known_providers().join(", ");
    let text = match state.ai.get_status(&state.pool).await {
        Ok(s) => format!(
            "🤖 Konfigurasi AI\n\nProvider: {}\nModel: {}\nBase URL: {}\nAPI key: {}\nSumber: {}\n\nUbah (admin):\n/ai_provider <provider> [base_url]\n/ai_model <nama-model>\n/ai_key <api-key> (pesan otomatis dihapus)\n\nProvider bawaan: {}, custom (wajib base_url)",
            s.provider,
            s.model,
            s.base_url,
            if s.configured { "tersedia ✅" } else { "belum lengkap ⚠️" },
            s.source,
            providers
        ),
        Err(e) => format!("🤖 Konfigurasi AI\n\n❌ {e}"),
    };
    safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
}

async fn ai_command(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    command: &str,
    rest: &str,
    user_id: &str,
) -> ResponseResult<()> {
    let command = match command {
        "/ai-model" => "/ai_model",
        "/ai-key" => "/ai_key",
        "/ai-provider" => "/ai_provider",
        other => other,
    };
    // /ai_key berisi rahasia: hapus pesannya sebelum hal lain.
    if command == "/ai_key" {
        let _ = bot.delete_message(msg.chat.id, msg.id).await;
    }
    if !is_admin(state, user_id) {
        bot.send_message(
            msg.chat.id,
            "⛔ Hanya admin yang boleh mengubah konfigurasi AI.",
        )
        .await?;
        return Ok(());
    }

    let save = |key: &'static str, value: String| {
        let pool = state.pool.clone();
        async move { sk_db::repo::settings::set_setting(&pool, key, &value).await }
    };

    let reply = match command {
        "/ai_model" => {
            if rest.is_empty() || rest.len() > 200 || rest.chars().any(char::is_whitespace) {
                "Format: /ai_model <nama-model>\nContoh: /ai_model llama-3.3-70b-versatile"
                    .to_string()
            } else {
                match save("ai_model", rest.to_string()).await {
                    Ok(_) => format!("✅ Model AI diatur ke {rest}."),
                    Err(e) => format!("❌ Gagal menyimpan: {e}"),
                }
            }
        }
        "/ai_key" => {
            if rest.len() < 8 || rest.len() > 500 || rest.chars().any(char::is_whitespace) {
                "Format: /ai_key <api-key> (tanpa spasi, minimal 8 karakter)".to_string()
            } else {
                match save("ai_api_key", rest.to_string()).await {
                    Ok(_) => "✅ API key AI disimpan (pesanmu sudah dihapus).".to_string(),
                    Err(e) => format!("❌ Gagal menyimpan: {e}"),
                }
            }
        }
        "/ai_provider" => {
            let mut it = rest.split_whitespace();
            let provider = it.next().unwrap_or("").to_lowercase();
            let base_url = it.next().unwrap_or("").to_string();
            let known = state.ai.known_providers();
            let url_ok = base_url.is_empty()
                || ((base_url.starts_with("http://") || base_url.starts_with("https://"))
                    && base_url.len() <= 500);
            if provider.is_empty()
                || !(known.contains(&provider.as_str()) || provider == "custom")
                || !url_ok
                || (provider == "custom" && base_url.is_empty())
            {
                format!(
                    "Format: /ai_provider <provider> [base_url]\nProvider: {}, custom (wajib base_url http/https)",
                    known.join(", ")
                )
            } else {
                // base_url kosong = pakai URL bawaan provider.
                let a = save("ai_provider", provider.clone()).await;
                let b = save("ai_base_url", base_url).await;
                match (a, b) {
                    (Ok(_), Ok(_)) => format!("✅ Provider AI diatur ke {provider}. Pastikan model dan API key sesuai provider ini."),
                    _ => "❌ Gagal menyimpan konfigurasi.".to_string(),
                }
            }
        }
        _ => return Ok(()),
    };
    bot.send_message(msg.chat.id, reply).await?;
    Ok(())
}
