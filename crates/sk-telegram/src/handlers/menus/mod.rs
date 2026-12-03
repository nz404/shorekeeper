//! Domain dispatchers for Telegram menu callbacks and text commands.

mod ai;
mod docker;
mod maintenance;
mod notes;
mod ping;
mod proxmox;
mod reminder;
mod report;
mod snmp;
mod ssh;
mod troubleshoot;
pub(super) mod ui;

use teloxide::prelude::*;
use teloxide::types::{ChatId, MessageId};

use crate::state::BotState;

pub async fn handle_callback(
    bot: &Bot,
    qid: &str,
    data: &str,
    user_id: &str,
    chat_id: ChatId,
    message_id: MessageId,
    state: &BotState,
) -> bool {
    ping::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || reminder::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || ssh::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || notes::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || report::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || docker::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || proxmox::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || snmp::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || maintenance::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || troubleshoot::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
        || ai::handle_callback(bot, qid, data, user_id, chat_id, message_id, state).await
}

pub async fn handle_text_command(
    bot: &Bot,
    msg: &Message,
    state: &BotState,
    trimmed: &str,
    lower: &str,
    user_id: &str,
) -> ResponseResult<bool> {
    let first = lower.split_whitespace().next().unwrap_or("");
    let command = first.split('@').next().unwrap_or(first);

    Ok(
        ping::handle_text_command(bot, msg, state, trimmed, command, user_id).await?
            || ssh::handle_text_command(bot, msg, state, trimmed, command, user_id).await?
            || notes::handle_text_command(bot, msg, state, trimmed, command, user_id).await?
            || report::handle_text_command(bot, msg, state, trimmed, command, user_id).await?
            || ai::handle_text_command(bot, msg, state, trimmed, command, user_id).await?
            || maintenance::handle_text_command(bot, msg, state, trimmed, command, user_id).await?,
    )
}
