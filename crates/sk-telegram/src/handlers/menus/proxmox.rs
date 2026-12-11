//! Proxmox menu callbacks and rendering.

use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::safe_edit,
    menus::ui::{back_row, btn, limit, short},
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
    if data != "menu_proxmox" {
        return false;
    }
    let _ = bot
        .answer_callback_query(qid)
        .text("INFO: Mengambil data Proxmox...")
        .await;
    show_proxmox_menu(bot, chat_id, message_id, state).await;
    true
}

async fn show_proxmox_menu(bot: &Bot, chat_id: ChatId, message_id: MessageId, state: &BotState) {
    let markup = InlineKeyboardMarkup::new(vec![vec![btn("Refresh", "menu_proxmox")], back_row()]);

    let clusters: Vec<sk_infra::proxmox::PveCluster> =
        sk_db::repo::proxmox::get_all_clusters(&state.pool)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect();

    if clusters.is_empty() {
        safe_edit(
            bot,
            chat_id,
            message_id,
            "Proxmox\n\nBelum ada cluster. Tambahkan lewat dashboard web (menu Proxmox).",
            None,
            Some(markup),
        )
        .await;
        return;
    }

    let resources: Vec<sk_infra::proxmox::PveResource> =
        match state.proxmox.get_resources(&clusters).await {
            Ok(r) => r,
            Err(e) => {
                safe_edit(
                    bot,
                    chat_id,
                    message_id,
                    &limit(&format!("Proxmox\n\nError: {e}")),
                    None,
                    Some(markup),
                )
                .await;
                return;
            }
        };

    let guests: Vec<_> = resources
        .iter()
        .filter(|r| matches!(r.r#type.as_deref(), Some("qemu") | Some("lxc")))
        .collect();
    let running = guests
        .iter()
        .filter(|r| r.status.as_deref() == Some("running"))
        .count();

    let mut text = format!(
        "Proxmox — {} VM/CT ({} berjalan, {} berhenti)\n\n",
        guests.len(),
        running,
        guests.len() - running
    );
    let mut last_cluster = String::new();
    for r in guests.iter().take(40) {
        if r.cluster_name != last_cluster {
            text.push_str(&format!("- {}\n", r.cluster_name));
            last_cluster = r.cluster_name.clone();
        }
        let status = if r.status.as_deref() == Some("running") {
            "UP"
        } else {
            "DOWN"
        };
        text.push_str(&format!(
            "{} {} {} {} — {}\n",
            status,
            r.r#type.as_deref().unwrap_or("?"),
            r.vmid
                .map(|v| v.to_string())
                .unwrap_or_else(|| "-".to_string()),
            short(r.name.as_deref().unwrap_or("-"), 30),
            r.node.as_deref().unwrap_or("-")
        ));
    }
    if guests.len() > 40 {
        text.push_str(&format!(
            "... dan {} lainnya (lihat dashboard web)\n",
            guests.len() - 40
        ));
    }
    safe_edit(bot, chat_id, message_id, &limit(&text), None, Some(markup)).await;
}
