use riti::keycodes::*;

/// riti's key code for a typed character, or None when riti does not take it
/// (space, control characters, non-ASCII). Bridges pass the character; this
/// keeps one mapping for fcitx5 and ibus.
pub fn riti_key(c: char) -> Option<u16> {
    Some(match c {
        // VC_A..VC_Z, VC_A_SHIFT..VC_Z_SHIFT and VC_1..VC_9 are contiguous in riti.
        'a'..='z' => VC_A + (c as u16 - 'a' as u16),
        'A'..='Z' => VC_A_SHIFT + (c as u16 - 'A' as u16),
        '1'..='9' => VC_1 + (c as u16 - '1' as u16),
        '0' => VC_0,
        '`' => VC_GRAVE,
        '~' => VC_TILDE,
        '!' => VC_EXCLAIM,
        '@' => VC_AT,
        '#' => VC_HASH,
        '$' => VC_DOLLAR,
        '%' => VC_PERCENT,
        '^' => VC_CIRCUM,
        '&' => VC_AMPERSAND,
        '*' => VC_ASTERISK,
        '(' => VC_PAREN_LEFT,
        ')' => VC_PAREN_RIGHT,
        '-' => VC_MINUS,
        '_' => VC_UNDERSCORE,
        '=' => VC_EQUALS,
        '+' => VC_PLUS,
        '[' => VC_BRACKET_LEFT,
        ']' => VC_BRACKET_RIGHT,
        '{' => VC_BRACE_LEFT,
        '}' => VC_BRACE_RIGHT,
        '\\' => VC_BACK_SLASH,
        '|' => VC_BAR,
        ';' => VC_SEMICOLON,
        ':' => VC_COLON,
        '\'' => VC_APOSTROPHE,
        '"' => VC_QUOTE,
        ',' => VC_COMMA,
        '<' => VC_LESS,
        '.' => VC_PERIOD,
        '>' => VC_GREATER,
        '/' => VC_SLASH,
        '?' => VC_QUESTION,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::riti_key;
    use riti::keycodes::*;

    #[test]
    fn letters_digits_and_punctuation() {
        assert_eq!(riti_key('a'), Some(VC_A));
        assert_eq!(riti_key('z'), Some(VC_Z));
        assert_eq!(riti_key('A'), Some(VC_A_SHIFT));
        assert_eq!(riti_key('Z'), Some(VC_Z_SHIFT));
        assert_eq!(riti_key('0'), Some(VC_0));
        assert_eq!(riti_key('1'), Some(VC_1));
        assert_eq!(riti_key('9'), Some(VC_9));
        assert_eq!(riti_key('"'), Some(VC_QUOTE));
        assert_eq!(riti_key('?'), Some(VC_QUESTION));
        assert_eq!(riti_key('`'), Some(VC_GRAVE));
    }

    #[test]
    fn every_printable_ascii_char_except_space_is_mapped() {
        for c in '!'..='~' {
            assert!(riti_key(c).is_some(), "{c:?}");
        }
    }

    #[test]
    fn other_chars_are_not_mapped() {
        for c in [' ', '\n', '\t', 'é', 'আ', '😀'] {
            assert_eq!(riti_key(c), None, "{c:?}");
        }
    }
}
