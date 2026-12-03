/// Sends infrastructure alerts to configured destinations.
pub mod alert;
/// Coordinates approval and execution of automatic fixes.
pub mod autofix;
/// Collects and analyzes server logs.
pub mod log_aggregator;
/// Collects server metrics and runs monitoring jobs.
pub mod monitor;
/// Periodically checks configured ping targets.
pub mod ping_monitor;
/// Schedules and dispatches user reminders.
pub mod reminder;
/// Builds and sends daily and weekly reports.
pub mod reporter;
/// Periodically polls configured SNMP devices.
pub mod snmp_monitor;
/// Configures and executes scheduled SSH maintenance.
pub mod ssh_maintenance;
/// Tracks and summarizes service uptime.
pub mod uptime;

// Keep existing Telegram message formatting; MarkdownV2 requires escaping every template.
#[allow(deprecated)]
pub fn legacy_markdown() -> teloxide::types::ParseMode {
    teloxide::types::ParseMode::Markdown
}
