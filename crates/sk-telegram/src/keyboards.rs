use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

pub fn help_menu() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback("🖥️ Monitor Server", "menu_monitor"),
            InlineKeyboardButton::callback("📡 Ping Target", "menu_ping"),
        ],
        vec![
            InlineKeyboardButton::callback("🐳 Docker", "menu_docker"),
            InlineKeyboardButton::callback("☁️ Proxmox", "menu_proxmox"),
        ],
        vec![
            InlineKeyboardButton::callback("🔌 SNMP / MikroTik", "menu_snmp"),
            InlineKeyboardButton::callback("🔑 Alias SSH", "menu_ssh"),
        ],
        vec![
            InlineKeyboardButton::callback("⏰ Reminder", "menu_reminder"),
            InlineKeyboardButton::callback("📝 Notes", "menu_notes"),
        ],
        vec![
            InlineKeyboardButton::callback("📋 Jadwal Laporan", "menu_report"),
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
        "⬅️ Kembali",
        "back_to_help",
    )]])
}
