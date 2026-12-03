//! Shared Telegram menu buttons and text truncation helpers.

use teloxide::types::InlineKeyboardButton;

pub(super) fn btn(label: impl Into<String>, data: impl Into<String>) -> InlineKeyboardButton {
    InlineKeyboardButton::callback(label, data)
}

pub(super) fn back_row() -> Vec<InlineKeyboardButton> {
    vec![btn("?? Kembali", "back_to_help")]
}

pub(super) fn short(text: &str, max_chars: usize) -> String {
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push('?');
    }
    out
}

pub(super) fn limit(text: &str) -> String {
    sk_config::truncate_utf8(text, 3800).to_string()
}
