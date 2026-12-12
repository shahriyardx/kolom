//! Avro phonetic word search, from upodesh 0.4.0 (MIT, Copyright (c) 2025
//! OpenBangla; see LICENSE-upodesh), searching Kolom's word list instead of
//! upodesh's own.
#![allow(dead_code)]
use fst::raw::{Fst, Node};
use std::collections::{HashMap, HashSet};

/// Kolom's words, in upodesh's key encoding (see crate::words).
static WORDS: LazyLock<FstTree<&'static [u8]>> = LazyLock::new(|| FstTree::from_fst(crate::words::WORDS_BYTES));
static SUGGEST: LazyLock<Suggest> = LazyLock::new(Suggest::new);

/// Bangla words that the typed letters can spell, Avro style.
pub fn search(input: &str) -> Vec<String> {
    SUGGEST.suggest(input)
}

pub fn fix_string(s: &str) -> String {
    let s = s.trim();
    let mut prev = ' ';
    let mut result = String::new();

    for (i, c) in s.char_indices() {
        // Fix string for o. In the beginning, after punctuations etc it should be capital O
        if (c == 'o' || c == 'O') && (i == 0 || !prev.is_ascii_alphabetic()) {
            result.push('O');
        } else if c.is_ascii_alphanumeric() || c == '`' {
            result.push(c.to_ascii_lowercase());
        }

        prev = c;
    }

    result
}



#[derive(Clone)]
pub struct FstTree<D: AsRef<[u8]>> {
    fst: Fst<D>,
}

impl<D: AsRef<[u8]>> FstTree<D> {
    pub fn from_fst(data: D) -> FstTree<D> {
        let fst = Fst::new(data).expect("Failed to create FST from bytes");
        Self { fst }
    }

    pub fn match_longest_common_prefix<'a>(&self, prefix: &'a str) -> (&'a str, &'a str, bool) {
        let mut iter = prefix.chars();
        let mut index = 0;
        let mut node = self.fst.root();

        while let Some(c) = iter.next() {
            match node.find_input(c as u8) {
                Some(addr) => {
                    node = self.fst.node(node.transition_addr(addr));
                    index += c.len_utf8();
                }
                None => break,
            }
        }

        let (matched_prefix, remaining) = prefix.split_at(index);

        (matched_prefix, remaining, node.is_final())
    }

    pub fn matching_node<'a>(&'a self, word: &str) -> Option<FstNode<'a, D>> {
        let mut iter = word.chars();
        let mut node = self.fst.root();

        while let Some(c) = iter.next() {
            match node.find_input(c as u8) {
                Some(addr) => {
                    node = self.fst.node(node.transition_addr(addr));
                }
                None => return None,
            }
        }

        Some(FstNode {
            fst: &self.fst,
            node,
            word: word.to_string(),
        })
    }
}

#[derive(Clone)]
pub struct FstNode<'a, D: AsRef<[u8]>> {
    fst: &'a Fst<D>,
    node: Node<'a>,
    word: String,
}

impl<'a, D: AsRef<[u8]>> FstNode<'a, D> {
    pub fn get_matching_node(&self, suffix: &str) -> Option<FstNode<'a, D>> {
        let mut iter = suffix.chars();
        let mut node = self.node;

        while let Some(c) = iter.next() {
            match node.find_input(c as u8) {
                Some(addr) => {
                    node = self.fst.node(node.transition_addr(addr));
                }
                None => return None,
            }
        }

        let word = self.word.clone() + suffix;

        Some(FstNode {
            fst: self.fst,
            node,
            word,
        })
    }

    pub fn get_matching_node_by_char(&self, suffix: char) -> Option<FstNode<'a, D>> {
        let mut node = self.node;

        match node.find_input(suffix as u8) {
            Some(addr) => {
                node = self.fst.node(node.transition_addr(addr));
            }
            None => return None,
        }

        Some(FstNode {
            fst: self.fst,
            node,
            word: format!("{}{}", self.word, suffix),
        })
    }

    pub fn get_word(self) -> Option<String> {
        if self.node.is_final() {
            Some(self.word)
        } else {
            None
        }
    }
}



use std::sync::LazyLock;
use serde::Deserialize;



static PATTERNS: LazyLock<FstTree<&[u8]>> = LazyLock::new(|| FstTree::from_fst(include_bytes!("patterns.fst")));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Block {
    pub transliterate: Vec<String>,
    pub entire_block_optional: Option<bool>,
}

pub struct Suggest {
    patterns: HashMap<String, Block>,
    common_suffixes: Vec<String>,
}

impl Suggest {
    pub fn new() -> Self {
        let patterns_data = include_bytes!("preprocessed-patterns.json");
        let common_data = include_bytes!("source-common-patterns.json");

        let patterns: HashMap<String, Block> = serde_json::from_slice(patterns_data).unwrap();
        let common_suffixes = serde_json::from_slice(common_data).unwrap();

        Suggest {
            patterns,
            common_suffixes,
        }
    }

    pub fn suggest(&self, input: &str) -> Vec<String> {
        let words = &*WORDS;
        let patterns = &*PATTERNS;
        let input = fix_string(input);

        let (matched, mut remaining, _) = patterns.match_longest_common_prefix(&input);

        let matched_patterns = if let Some(block) = self.patterns.get(matched) {
            &block.transliterate
        } else {
            return vec![];
        };

        let mut matched_nodes = matched_patterns
            .iter()
            .filter_map(|p| words.matching_node(p))
            .collect::<Vec<_>>();

        let additional_nodes = matched_nodes
            .iter()
            .flat_map(|node| {
                self.common_suffixes
                    .iter()
                    .filter_map(|suffix| node.get_matching_node(suffix))
            })
            .collect::<Vec<_>>();

        matched_nodes.extend(additional_nodes);

        while !remaining.is_empty() {
            let (mut new_matched, new_remaining, mut complete) =
                patterns.match_longest_common_prefix(remaining);

            if !complete {
                for i in (0..remaining.len()).rev() {
                    (new_matched, _, complete) =
                        patterns.match_longest_common_prefix(&remaining[..i]);

                    if complete {
                        remaining = &remaining[i..];
                        break;
                    }
                }
            } else {
                remaining = new_remaining;
            }

            let new_matched_patterns = if let Some(block) = self.patterns.get(new_matched) {
                &block.transliterate
            } else {
                // If no patterns match, we can stop here
                break;
            };

            let new_matched_nodes = new_matched_patterns
                .iter()
                .flat_map(|p| {
                    matched_nodes
                        .iter()
                        .filter_map(|node| node.get_matching_node(p))
                })
                .collect::<Vec<_>>();

            if self
                .patterns
                .get(new_matched)
                .map_or(false, |v| v.entire_block_optional.is_some())
            {
                // Entirely optional patterns like "([ওোঅ]|(অ্য)|(য়ো?))?" may not yield any result
                matched_nodes.extend(new_matched_nodes);
            } else {
                matched_nodes = new_matched_nodes;
            }

            let additional_matched_nodes = matched_nodes
                .iter()
                .flat_map(|node| {
                    self.common_suffixes
                        .iter()
                        .filter_map(|suffix| node.get_matching_node(suffix))
                })
                .collect::<Vec<_>>();
            matched_nodes.extend(additional_matched_nodes);
        }

        let suggestions: HashSet<_> = matched_nodes
            .into_iter()
            .filter_map(|n| n.get_word())
            .collect();
        suggestions.into_iter().collect()
    }
}


#[cfg(test)]
mod tests {
    use super::search;

    #[test]
    fn finds_common_words() {
        assert!(search("amra").contains(&"আমরা".to_string()));
        assert!(search("shadhinota").contains(&"স্বাধীনতা".to_string()));
        assert!(search("dukkho").contains(&"দুঃখ".to_string()));
    }
}
