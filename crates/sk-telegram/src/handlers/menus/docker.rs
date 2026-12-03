//! Docker menu callbacks and rendering.

use sk_infra::docker::DockerService;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::{is_admin, safe_edit},
    menus::ui::{btn, limit, short},
};
use crate::state::BotState;

mod render;
use render::{server_by_index, show_docker_container, show_docker_containers, show_docker_servers};

pub(super) async fn handle_callback(
    bot: &Bot,
    qid: &str,
    data: &str,
    user_id: &str,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) -> bool {
    if data == "menu_docker" {
        let _ = bot.answer_callback_query(qid).await;
        show_docker_servers(bot, chat_id, message_id, state).await;
        return true;
    }

    if let Some(idx) = data
        .strip_prefix("dk_srv_")
        .and_then(|s| s.parse::<usize>().ok())
    {
        let _ = bot
            .answer_callback_query(qid)
            .text("🐳 Mengambil daftar container...")
            .await;
        show_docker_containers(bot, chat_id, message_id, state, idx).await;
        return true;
    }
    if let Some(rest) = data.strip_prefix("dk_c_") {
        let mut it = rest.splitn(2, '_');
        if let (Some(Ok(idx)), Some(container_id)) =
            (it.next().map(|s| s.parse::<usize>()), it.next())
        {
            let _ = bot.answer_callback_query(qid).await;
            show_docker_container(bot, chat_id, message_id, state, idx, container_id).await;
            return true;
        }
    }
    if let Some(rest) = data.strip_prefix("dk_a_") {
        let mut it = rest.splitn(3, '_');
        if let (Some(Ok(idx)), Some(action), Some(container_id)) =
            (it.next().map(|s| s.parse::<usize>()), it.next(), it.next())
        {
            if !is_admin(state, user_id) {
                crate::handlers::common::answer_admin_only(bot, qid).await;
                return true;
            }
            let _ = bot
                .answer_callback_query(qid)
                .text("⏳ Menjalankan aksi...")
                .await;
            let text = match server_by_index(state, idx).await {
                Some((alias, config)) => {
                    match DockerService::control_container(
                        &state.ssh,
                        &config,
                        container_id,
                        action,
                    )
                    .await
                    {
                        Ok(output) => format!(
                            "✅ {action} {container_id} di {alias}\n\n{}",
                            short(output.trim(), 500)
                        ),
                        Err(error) => format!("❌ Gagal {action} {container_id}: {error}"),
                    }
                }
                None => "❌ Server tidak ditemukan.".to_string(),
            };
            let markup = InlineKeyboardMarkup::new(vec![vec![
                btn(
                    "⬅️ Container",
                    format!("dk_c_{idx}_{cid}", cid = container_id),
                ),
                btn("📋 Daftar", format!("dk_srv_{idx}")),
            ]]);
            safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
            return true;
        }
    }
    if let Some(rest) = data.strip_prefix("dk_l_") {
        let mut it = rest.splitn(2, '_');
        if let (Some(Ok(idx)), Some(container_id)) =
            (it.next().map(|s| s.parse::<usize>()), it.next())
        {
            let _ = bot
                .answer_callback_query(qid)
                .text("📋 Mengambil log...")
                .await;
            let text = match server_by_index(state, idx).await {
                Some((alias, config)) => {
                    match DockerService::get_container_logs(&state.ssh, &config, container_id, 40)
                        .await
                    {
                        Ok(logs) => {
                            let keep = 3300usize;
                            let tail = if logs.len() > keep {
                                let mut start = logs.len() - keep;
                                while start < logs.len() && !logs.is_char_boundary(start) {
                                    start += 1;
                                }
                                &logs[start..]
                            } else {
                                logs.as_str()
                            };
                            format!("📋 Log {container_id} @ {alias}\n\n{tail}")
                        }
                        Err(error) => format!("❌ Gagal mengambil log: {error}"),
                    }
                }
                None => "❌ Server tidak ditemukan.".to_string(),
            };
            let markup = InlineKeyboardMarkup::new(vec![vec![btn(
                "⬅️ Container",
                format!("dk_c_{idx}_{cid}", cid = container_id),
            )]]);
            safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
            return true;
        }
    }

    false
}
