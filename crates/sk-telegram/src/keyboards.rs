use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

pub fn help_menu() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback("🖥️ Server Monitor", "menu_monitor"),
            InlineKeyboardButton::callback("📡 Ping Targets", "menu_ping"),
        ],
        vec![
            InlineKeyboardButton::callback("🐳 Docker", "menu_docker"),
            InlineKeyboardButton::callback("☁️ Proxmox", "menu_proxmox"),
        ],
        vec![
            InlineKeyboardButton::callback("🔌 SNMP / MikroTik", "menu_snmp"),
            InlineKeyboardButton::callback("🔑 SSH Aliases", "menu_ssh"),
        ],
        vec![
            InlineKeyboardButton::callback("⏰ Reminder", "menu_reminder"),
            InlineKeyboardButton::callback("📝 Notes", "menu_notes"),
        ],
        vec![
            InlineKeyboardButton::callback("📋 Report Schedule", "menu_report"),
            InlineKeyboardButton::callback("🤖 AI Config", "menu_ai"),
        ],
        vec![
            InlineKeyboardButton::callback("🛠️ Troubleshoot", "menu_troubleshoot"),
            InlineKeyboardButton::callback("🔄 Maintenance", "menu_maintenance"),
        ],
    ])
}

pub fn back_button() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::callback(
        "⬅️ Back",
        "back_to_help",
    )]])
}
