//! Kolom's word data: how common each word is, and which words follow which.
//! Built from data/*.tsv.gz by build.rs.
use fst::raw::Fst;
use fst::{IntoStreamer, Map, Streamer};
use std::sync::LazyLock;

/// The words FST: keys in upodesh's encoding, values = frequency class.
pub(crate) static WORDS_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/words.fst"));
pub(crate) static WORDS: LazyLock<Fst<&'static [u8]>> = LazyLock::new(|| Fst::new(WORDS_BYTES).unwrap());
static PAIRS: LazyLock<Map<&'static [u8]>> =
    LazyLock::new(|| Map::new(&include_bytes!(concat!(env!("OUT_DIR"), "/pairs.fst"))[..]).unwrap());

/// Precomposed য় ড় ঢ়, the form riti's word list uses.
pub fn norm(word: &str) -> String {
    word.replace("\u{9af}\u{9bc}", "\u{9df}").replace("\u{9a1}\u{9bc}", "\u{9dc}").replace("\u{9a2}\u{9bc}", "\u{9dd}")
}

/// upodesh's key encoding: each Bangla char as its low byte.
pub(crate) fn key(word: &str) -> Option<Vec<u8>> {
    norm(word).chars().map(|c| ((0x0980..=0x09FF).contains(&(c as u32))).then_some(c as u8)).collect()
}

/// How common a word is: 0 (unknown) to 255.
pub fn frequency(word: &str) -> u8 {
    key(word).and_then(|k| WORDS.get(k)).map_or(0, |o| o.value().min(255) as u8)
}

fn pair_key(prev: &str, word: &str) -> String {
    format!("{}\0{}", norm(prev), norm(word))
}

/// How often `word` follows `prev`: 0 (never seen) to 255.
pub fn follows(prev: &str, word: &str) -> u8 {
    PAIRS.get(pair_key(prev, word)).map_or(0, |v| v.min(255) as u8)
}

/// Up to `n` words that most often follow `prev`, best first.
pub fn next_words(prev: &str, n: usize) -> Vec<String> {
    let start = format!("{}\0", norm(prev));
    let end = format!("{}\u{1}", norm(prev));
    let mut found = Vec::new();
    let mut stream = PAIRS.range().ge(&start).lt(&end).into_stream();
    while let Some((k, v)) = stream.next() {
        let word = String::from_utf8_lossy(&k[start.len()..]).into_owned();
        found.push((v, word));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    found.into_iter().take(n).map(|(_, w)| w).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_words_are_more_common() {
        assert!(frequency("আমি") > 150, "{}", frequency("আমি"));
        assert!(frequency("আমি") > frequency("অংশুক"));
        assert_eq!(frequency("notaword"), 0);
    }

    #[test]
    fn lookups_accept_both_forms_of_ya() {
        // য + ় and য় are the same letter.
        assert_eq!(frequency("ভয\u{9bc}"), frequency("ভ\u{9df}"));
        assert_eq!(norm("ভয\u{9bc}"), "ভ\u{9df}");
    }

    #[test]
    fn next_words_follow_a_common_word() {
        let next = next_words("আমি", 5);
        assert_eq!(next.len(), 5, "{next:?}");
        assert!(follows("আমি", &next[0]) >= follows("আমি", &next[4]));
        assert!(next_words("notaword", 5).is_empty());
    }
}
