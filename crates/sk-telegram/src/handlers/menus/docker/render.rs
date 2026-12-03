//! Docker menu data loading and rendering.

use sk_infra::docker::DockerService;
use sk_infra::ssh::SshConfig;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, MessageId};

use crate::handlers::{
    common::safe_edit,
    menus::ui::{back_row, btn, limit, short},
};
use crate::state::BotState;

pub(super) async fn server_by_index(state: &BotState, idx: usize) -> Option<(String, SshConfig)> {
    let list = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .ok()?;
    let s = list.into_iter().nth(idx)?;
    let config = SshConfig::from_server_alias(&s, Some(15_000));
    Some((s.alias, config))
}

pub(super) async fn show_docker_servers(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) {
    let aliases = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .unwrap_or_default();
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for (i, a) in aliases.iter().enumerate() {
        pair.push(btn(
            format!("🖥 {}", short(&a.alias, 18)),
            format!("dk_srv_{i}"),
        ));
        if pair.len() == 2 {
            rows.push(std::mem::take(&mut pair));
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(back_row());

    let text = if aliases.is_empty() {
        "🐳 Docker\n\nBelum ada alias SSH. Tambahkan lewat menu Alias SSH (/ssh_add)."
    } else {
        "🐳 Docker\n\nPilih server:"
    };
    safe_edit(
        bot,
        chat_id,
        message_id,
        text,
        None,
        Some(InlineKeyboardMarkup::new(rows)),
    )
    .await;
}

pub(super) async fn show_docker_containers(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
    idx: usize,
) {
    let back = InlineKeyboardMarkup::new(vec![vec![btn("⬅️ Server", "menu_docker")]]);
    let Some((alias, cfg)) = server_by_index(state, idx).await else {
        safe_edit(
            bot,
            chat_id,
            message_id,
            "❌ Server tidak ditemukan.",
            None,
            Some(back),
        )
        .await;
        return;
    };

    let result = DockerService::list_containers(&state.ssh, &cfg, &alias).await;
    if let Some(err) = result.error {
        let markup = InlineKeyboardMarkup::new(vec![vec![
            btn("🔄 Coba lagi", format!("dk_srv_{idx}")),
            btn("⬅️ Server", "menu_docker"),
        ]]);
        safe_edit(
            bot,
            chat_id,
            message_id,
            &limit(&format!("🐳 {alias}\n\n❌ {err}")),
            None,
            Some(markup),
        )
        .await;
        return;
    }

    let mut text = format!("🐳 {} — {} container\n\n", alias, result.containers.len());
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    let mut pair: Vec<InlineKeyboardButton> = Vec::new();
    for c in result.containers.iter().take(30) {
        text.push_str(&format!(
            "{} {} — {}\n",
            if c.running { "🟢" } else { "🔴" },
            short(&c.name, 30),
            short(&c.status, 30)
        ));
        pair.push(btn(short(&c.name, 20), format!("dk_c_{idx}_{}", c.id)));
        if pair.len() == 2 {
            rows.push(std::mem::take(&mut pair));
        }
    }
    if !pair.is_empty() {
        rows.push(pair);
    }
    rows.push(vec![
        btn("🔄 Refresh", format!("dk_srv_{idx}")),
        btn("⬅️ Server", "menu_docker"),
    ]);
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

pub(super) async fn show_docker_container(
    bot: &Bot,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
    idx: usize,
    cid: &str,
) {
    let back = InlineKeyboardMarkup::new(vec![vec![btn("⬅️ Daftar", format!("dk_srv_{idx}"))]]);
    let Some((alias, cfg)) = server_by_index(state, idx).await else {
        safe_edit(
            bot,
            chat_id,
            message_id,
            "❌ Server tidak ditemukan.",
            None,
            Some(back),
        )
        .await;
        return;
    };

    let result = DockerService::list_containers(&state.ssh, &cfg, &alias).await;
    let Some(c) = result.containers.iter().find(|c| c.id == cid) else {
        safe_edit(
            bot,
            chat_id,
            message_id,
            "❌ Container tidak ditemukan (mungkin sudah dihapus).",
            None,
            Some(back),
        )
        .await;
        return;
    };

    let text = limit(&format!(
        "🐳 {}\n\nServer: {}\nID: {}\nImage: {}\nStatus: {} {}\nPorts: {}",
        c.name,
        alias,
        c.id,
        c.image,
        if c.running { "🟢" } else { "🔴" },
        c.status,
        if c.ports.is_empty() {
            "-"
        } else {
            c.ports.as_str()
        }
    ));
    let mut rows = vec![vec![
        btn("▶️ Start", format!("dk_a_{idx}_start_{}", c.id)),
        btn("⏹ Stop", format!("dk_a_{idx}_stop_{}", c.id)),
        btn("🔁 Restart", format!("dk_a_{idx}_restart_{}", c.id)),
    ]];
    rows.push(vec![
        btn("📋 Log", format!("dk_l_{idx}_{}", c.id)),
        btn("⬅️ Daftar", format!("dk_srv_{idx}")),
    ]);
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
