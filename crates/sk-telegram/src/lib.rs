/// Starts the Telegram bot and dispatch loop.
pub mod bot;
/// Implements Telegram callbacks and text commands.
pub mod handlers;
/// Builds shared Telegram inline keyboards.
pub mod keyboards;
/// Defines shared state for bot handlers.
pub mod state;

pub use bot::start_bot;
pub use state::BotState;
