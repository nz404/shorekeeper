use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

pub fn help_menu() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback("Monitor", "menu_monitor"),
            InlineKeyboardButton::callback("Ping Targets", "menu_ping"),
        ],
        vec![
            InlineKeyboardButton::callback("Docker", "menu_docker"),
            InlineKeyboardButton::callback("Proxmox", "menu_proxmox"),
        ],
        vec![
            InlineKeyboardButton::callback("SNMP", "menu_snmp"),
            InlineKeyboardButton::callback("SSH Aliases", "menu_ssh"),
        ],
        vec![
            InlineKeyboardButton::callback("Reminders", "menu_reminder"),
            InlineKeyboardButton::callback("Notes", "menu_notes"),
        ],
        vec![
            InlineKeyboardButton::callback("Report Schedule", "menu_report"),
            InlineKeyboardButton::callback("AI Config", "menu_ai"),
        ],
        vec![
            InlineKeyboardButton::callback("Troubleshoot", "menu_troubleshoot"),
            InlineKeyboardButton::callback("Maintenance", "menu_maintenance"),
        ],
    ])
}

pub fn help_menu_text(admin_name: &str, include_chat_hint: bool) -> String {
    let instruction = if include_chat_hint {
        "Silakan pilih menu di bawah atau langsung chat dengan SK."
    } else {
        "Silakan pilih menu di bawah:"
    };
    format!("*Shorekeeper (SK)* — Asisten Infrastruktur Kak {admin_name}\n\n{instruction}")
}

pub fn back_button() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::callback(
        "Back",
        "back_to_help",
    )]])
}

#[cfg(test)]
mod tests {
    use super::{help_menu, help_menu_text};
    use teloxide::types::InlineKeyboardButtonKind;

    fn contains_forbidden_symbol(text: &str) -> bool {
        text.chars().any(|character| {
            matches!(
                character as u32,
                0xFE0F
                    | 0x200D
                    | 0x2190..=0x21FF
                    | 0x2600..=0x27BF
                    | 0x2B00..=0x2BFF
                    | 0x1F000..=0x1FAFF
            )
        })
    }

    #[test]
    fn main_menu_text_and_keyboard_have_no_pictographs() {
        let keyboard = help_menu();
        let mut texts = vec![
            help_menu_text("Admin", true),
            help_menu_text("Admin", false),
        ];
        for button in keyboard.inline_keyboard.iter().flatten() {
            texts.push(button.text.clone());
        }

        assert!(texts.iter().all(|text| !contains_forbidden_symbol(text)));
    }

    #[test]
    fn main_menu_callback_data_is_unchanged() {
        let keyboard = help_menu();
        let callback_data: Vec<String> = keyboard
            .inline_keyboard
            .iter()
            .flatten()
            .map(|button| match &button.kind {
                InlineKeyboardButtonKind::CallbackData(data) => data.clone(),
                _ => panic!("main menu button must use callback data"),
            })
            .collect();

        assert_eq!(
            callback_data,
            [
                "menu_monitor",
                "menu_ping",
                "menu_docker",
                "menu_proxmox",
                "menu_snmp",
                "menu_ssh",
                "menu_reminder",
                "menu_notes",
                "menu_report",
                "menu_ai",
                "menu_troubleshoot",
                "menu_maintenance",
            ]
        );
    }
}
