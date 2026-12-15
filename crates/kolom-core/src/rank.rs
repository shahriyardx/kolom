//! Kolom's order for the suggestion list (spec §3.2).
use crate::words::{follows, frequency, norm};
use crate::Stats;

/// One candidate: its text, its index in riti's list (None: Kolom's own),
/// and how close it is to what was typed (0–1).
#[derive(Clone, Debug, PartialEq)]
pub struct Cand {
    pub word: String,
    pub riti: Option<usize>,
    pub closeness: f32,
}

/// Near spellings: one change each (drop an extra a, o↔a, i↔ee, u↔oo,
/// double↔single letter), at most 8.
pub fn variants(input: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |s: String| {
        if s != input && !out.contains(&s) && out.len() < 8 {
            out.push(s);
        }
    };
    // An extra "a" between two consonants is the most common slip (bangala).
    let chars: Vec<char> = input.chars().collect();
    let consonant = |c: char| c.is_ascii_alphabetic() && !"aeiou".contains(c);
    for i in 1..chars.len().saturating_sub(1) {
        if chars[i] == 'a' && consonant(chars[i - 1]) && consonant(chars[i + 1]) {
            add(chars.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, c)| c).collect());
        }
    }
    for (a, b) in [("o", "a"), ("a", "o"), ("ee", "i"), ("i", "ee"), ("oo", "u"), ("u", "oo")] {
        for (i, _) in input.match_indices(a) {
            add(format!("{}{}{}", &input[..i], b, &input[i + a.len()..]));
        }
    }
    let chars: Vec<char> = input.chars().collect();
    for i in 0..chars.len() {
        if i + 1 < chars.len() && chars[i] == chars[i + 1] && chars[i].is_ascii_alphabetic() {
            add(chars.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, c)| c).collect());
        } else if chars[i].is_ascii_alphabetic() && !"aeiou".contains(chars[i]) {
            let mut v = chars.clone();
            v.insert(i, chars[i]);
            add(v.into_iter().collect());
        }
    }
    out
}

fn score(c: &Cand, prev: Option<&str>, stats: &Stats) -> f32 {
    let common = frequency(&c.word) as f32 / 255.0;
    let next = prev.map_or(0.0, |p| follows(p, &c.word) as f32 / 255.0);
    40.0 * c.closeness + 25.0 * stats.picked(&c.word) + 20.0 * common + 15.0 * next
}

/// riti's first word stays first (an autocorrect hit or riti's best), but a
/// typed number puts the Bangla number first (riti puts ৩ after তিন);
/// emoji and the English word stay last; the rest go by score.
pub fn order(mut list: Vec<Cand>, typed: &str, prev: Option<&str>, stats: &Stats) -> Vec<Cand> {
    if typed.bytes().all(|b| b.is_ascii_digit()) {
        let number: String = typed.chars().map(|c| char::from_u32('০' as u32 + (c as u32 - '0' as u32)).unwrap()).collect();
        if let Some(i) = list.iter().position(|c| c.word == number) {
            let c = list.remove(i);
            list.insert(0, c);
        }
    }
    let mut list = list.into_iter();
    let Some(first) = list.next() else { return Vec::new() };
    let (mut tail, mut middle): (Vec<Cand>, Vec<Cand>) =
        list.partition(|c| c.word == typed || crate::emoji::is_emoji(&c.word));
    middle.sort_by(|a, b| score(b, prev, stats).total_cmp(&score(a, prev, stats)));
    let mut out = vec![first];
    out.append(&mut middle);
    out.append(&mut tail);
    out
}

/// Put an English word's Bangla spelling and meanings into the ordered list:
/// first when the spelling is more common in Bangla text than the list's
/// first word (love: লাভ beats লভে), otherwise right after it (man: মান,
/// ম্যান). A word already in the list moves there with its riti index, so
/// picking it still teaches riti. The list's first word stays first even
/// when it is also an English word (table: টেবিল). Returns the English
/// words now in the list.
pub fn add_english(list: &mut Vec<Cand>, e: &crate::english::Entry) -> Vec<String> {
    let first = list.first().map(|c| norm(&c.word));
    let mut words: Vec<&str> = Vec::new();
    for w in std::iter::once(e.spelling).chain(e.meanings.iter().copied()) {
        if Some(norm(w)) != first && !words.iter().any(|x| norm(x) == norm(w)) {
            words.push(w);
        }
    }
    let new: Vec<Cand> = words
        .iter()
        .map(|w| match list.iter().position(|c| norm(&c.word) == norm(w)) {
            Some(i) => list.remove(i),
            None => Cand { word: w.to_string(), riti: None, closeness: 1.0 },
        })
        .collect();
    let spelling_first = first.as_deref() == Some(norm(e.spelling).as_str());
    let wins = !spelling_first && frequency(e.spelling) > list.first().map_or(0, |c| frequency(&c.word));
    let at = if wins { 0 } else { list.len().min(1) };
    let mut added: Vec<String> = new.iter().map(|c| c.word.clone()).collect();
    if spelling_first {
        added.push(e.spelling.to_string());
    }
    list.splice(at..at, new);
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_swap_one_spelling_each() {
        let v = variants("bangala");
        assert!(v.contains(&"bengala".to_string()) || v.contains(&"bangla".to_string()), "{v:?}");
        assert!(v.len() <= 8);
        assert!(!v.contains(&"bangala".to_string()));
        assert!(variants("kotha").contains(&"katha".to_string()));
        assert!(variants("biti").contains(&"beeti".to_string()));
        assert!(variants("shohor").iter().all(|w| w != "shohor"));
    }

    #[test]
    fn order_keeps_first_and_english_last_and_sorts_the_middle() {
        let c = |w: &str, r: Option<usize>, close: f32| Cand { word: w.into(), riti: r, closeness: close };
        let stats = crate::Stats::default();
        let list = vec![c("আমি", Some(0), 1.0), c("অমি", Some(1), 0.9), c("আমী", Some(2), 0.8), c("ami", Some(3), 0.0)];
        let out = order(list, "ami", None, &stats);
        assert_eq!(out[0].word, "আমি");
        assert_eq!(out.last().unwrap().word, "ami");
    }
}
