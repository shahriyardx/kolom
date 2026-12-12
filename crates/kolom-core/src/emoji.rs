/// True when a suggestion is an emoji, not a word.
/// riti wraps emoji in the same punctuation as the typed text, e.g. "(😀)".
pub fn is_emoji(s: &str) -> bool {
    // Emoji style selector or keycap mark: always an emoji ("☺️", "1️⃣").
    if s.chars().any(|c| c == '\u{FE0F}' || c == '\u{20E3}') {
        return true;
    }
    // Otherwise: no letter or digit, and at least one pictograph.
    !s.chars().any(char::is_alphanumeric) && s.chars().any(is_pictograph)
}

// ponytail: hand-picked blocks, not the full Unicode Extended_Pictographic table.
// If an emoji slips through, add its block here or switch to a Unicode-data crate.
fn is_pictograph(c: char) -> bool {
    matches!(
        c as u32,
        0x1F000..=0x1FAFF
            | 0x2600..=0x27BF
            | 0x25AA..=0x25FE
            | 0x2300..=0x23FF
            | 0x2B00..=0x2BFF
            | 0x2190..=0x21FF
            | 0x203C
            | 0x2049
            | 0x2122
            | 0x2139
            | 0x3030
            | 0x303D
            | 0x3297
            | 0x3299
            | 0x00A9
            | 0x00AE
    )
}

#[cfg(test)]
mod tests {
    use super::is_emoji;

    #[test]
    fn real_riti_emoji_are_emoji() {
        // All seen in riti's output at the pinned commit.
        for s in ["⁉\u{fe0f}", "❓", "❔", "☺\u{fe0f}", "😀", "🫢", "🙊", "👨", "🌆", "😃", "1\u{fe0f}\u{20e3}"] {
            assert!(is_emoji(s), "{s:?}");
        }
    }

    #[test]
    fn emoji_wrapped_in_punctuation_are_emoji() {
        assert!(is_emoji("(😀)"));
        assert!(is_emoji("“👨”"));
    }

    #[test]
    fn words_and_punctuation_are_not_emoji() {
        for s in [
            "প\u{9cd}রশ\u{9cd}ন", "proshno", "“আমি”", "\"ami\"", "।", ".", "ঃ)", ":)", "১", "1", "?", "এক", "\"", "",
        ] {
            assert!(!is_emoji(s), "{s:?}");
        }
    }

    #[test]
    fn small_squares_are_emoji() {
        assert!(is_emoji("◽"));
        assert!(is_emoji("◾"));
        assert!(!is_emoji("ক"));
    }
}
