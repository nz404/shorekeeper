/// Manages SSH aliases and alias-related cleanup.
pub mod alias;
/// Stores chat history and conversation metadata.
pub mod chat;
/// Stores SSH maintenance configuration and run history.
pub mod maintenance;
/// Manages MikroTik device and statistics records.
pub mod mikrotik;
/// Stores and searches user notes.
pub mod note;
/// Manages ping targets and their status history.
pub mod ping;
/// Stores Proxmox cluster configuration.
pub mod proxmox;
/// Creates and queries user reminders.
pub mod reminder;
/// Records security and audit events.
pub mod security;
/// Reads and writes application settings.
pub mod settings;
/// Manages SNMP device records and state.
pub mod snmp;
/// Manages Telegram subscribers and group registrations.
pub mod telegram;
/// Stores uptime events and history.
pub mod uptime;
