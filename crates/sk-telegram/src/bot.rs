use teloxide::prelude::*;
use tracing::info;

use crate::handlers::callback::handle_callback;
use crate::handlers::text::handle_text;
use crate::state::BotState;

pub async fn start_bot(bot: Bot, state: BotState) {
    info!("✨ Bot Shorekeeper aktif!");

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(handle_text))
        .branch(Update::filter_callback_query().endpoint(handle_callback));

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![state])
        .build()
        .dispatch()
        .await;
}
