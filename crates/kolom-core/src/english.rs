//! English words: their Bangla spelling and meanings (data/english.tsv.gz).
use std::collections::HashMap;
use std::sync::LazyLock;

static TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/english.tsv"));

/// One English word's Bangla words.
#[derive(Debug)]
pub struct Entry {
    /// The word in Bangla letters: love → লাভ.
    pub spelling: &'static str,
    /// Up to two Bangla meanings, most common first: love → ভালোবাসা, প্রেম.
    pub meanings: Vec<&'static str>,
}

static MAP: LazyLock<HashMap<&'static str, Entry>> = LazyLock::new(|| {
    TEXT.lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            let word = f.next()?;
            let spelling = f.next()?;
            let meanings = f.next().unwrap_or("").split('|').filter(|m| !m.is_empty()).collect();
            Some((word, Entry { spelling, meanings }))
        })
        .collect()
});

/// The entry for a typed English word: all lowercase, or with only the first
/// letter capital (Organization). Any other capital means Avro (tO, baRi).
pub fn lookup(typed: &str) -> Option<&'static Entry> {
    let mut chars = typed.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() || !chars.all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    MAP.get(typed.to_ascii_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_words_lowercase_or_capitalized() {
        let e = lookup("love").unwrap();
        assert_eq!(e.spelling, "লাভ");
        assert!(e.meanings.contains(&"ভালোবাসা"), "{:?}", e.meanings);
        assert_eq!(lookup("Organization").unwrap().spelling, "অর্গানাইজেশন");
    }

    #[test]
    fn avro_capitals_and_non_words_find_nothing() {
        assert!(lookup("tO").is_none());
        assert!(lookup("loVe").is_none());
        assert!(lookup("love.").is_none());
        assert!(lookup("").is_none());
        assert!(lookup("xqzv").is_none());
    }

    #[test]
    fn function_words_have_a_spelling_but_no_meaning() {
        let e = lookup("to").unwrap();
        assert_eq!(e.spelling, "টু");
        assert!(e.meanings.is_empty(), "{:?}", e.meanings);
    }
}
