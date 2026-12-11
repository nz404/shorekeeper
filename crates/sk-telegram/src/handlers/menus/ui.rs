//! Shared Telegram menu buttons and text truncation helpers.

use teloxide::types::InlineKeyboardButton;

pub(super) fn btn(label: impl Into<String>, data: impl Into<String>) -> InlineKeyboardButton {
    InlineKeyboardButton::callback(label, data)
}

pub(super) fn back_row() -> Vec<InlineKeyboardButton> {
    vec![btn("Back", "back_to_help")]
}

pub(super) fn short(text: &str, max_chars: usize) -> String {
    let char_count = text.chars().count();
    if char_count <= max_chars {
        return text.to_string();
    }

    let suffix = if max_chars >= 3 {
        "...".to_string()
    } else {
        ".".repeat(max_chars)
    };
    let content_limit = max_chars.saturating_sub(suffix.chars().count());
    let boundary = text
        .char_indices()
        .take(content_limit)
        .filter(|(_, character)| character.is_whitespace())
        .map(|(index, _)| index)
        .last();

    match boundary {
        Some(index) if index > 0 => format!("{}{}", text[..index].trim_end(), suffix),
        _ => suffix,
    }
}

pub(super) fn limit(text: &str) -> String {
    sk_config::truncate_utf8(text, 3800).to_string()
}

#[cfg(test)]
mod tests {
    use super::short;

    #[test]
    fn short_truncates_at_a_word_boundary_and_is_utf8_safe() {
        assert_eq!(short("alpha beta gamma", 12), "alpha...");
        assert_eq!(short("databasealias", 8), "...");
        assert_eq!(short("serveur café long", 12), "serveur...");
    }
}
