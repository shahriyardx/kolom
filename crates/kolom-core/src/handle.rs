//! Every key decision, in one place for fcitx5 and ibus.
use crate::Session;

/// A key, as the bridges see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Char(char),
    Space,
    Enter,
    Escape,
    Backspace,
    Delete,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Other,
}

/// Held modifiers, and whether the field is private (password, PIN).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    /// Alt or Super.
    pub alt: bool,
    pub private: bool,
}

/// What the bridge does next: type `commit` (when not empty), then keep the
/// key (`used`) or give it to the app.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub commit: String,
    pub used: bool,
}

fn used() -> Outcome {
    Outcome { commit: String::new(), used: true }
}

impl Session {
    /// Handle one key press. See `Outcome`.
    pub fn handle(&mut self, kind: KeyKind, m: Mods) -> Outcome {
        if let Some(text) = self.english.take() {
            return self.handle_english(text, kind, m);
        }
        if self.view.next {
            if let Some(out) = self.handle_next(kind, m) {
                return out;
            }
        }
        if !self.in_session() && !m.ctrl && !m.alt && kind == KeyKind::Char('\\') {
            self.show_english(String::new());
            return used();
        }
        if self.in_session() && !m.alt {
            if kind == KeyKind::Delete && m.ctrl && self.has_list() {
                self.forget_highlighted();
                return used();
            }
            if kind == KeyKind::Backspace {
                // Shift is ignored: Avro typists often still hold it.
                self.backspace(m.ctrl);
                return used();
            }
            if !m.ctrl {
                let forward = matches!(kind, KeyKind::Right | KeyKind::Down) || (kind == KeyKind::Tab && !m.shift);
                let back = matches!(kind, KeyKind::Left | KeyKind::Up) || (kind == KeyKind::Tab && m.shift);
                match kind {
                    KeyKind::Escape => {
                        self.reset();
                        return used();
                    }
                    KeyKind::Enter => {
                        let commit = if self.settings().list.enter_commits { self.finish(m.private) } else { self.drop_word() };
                        return Outcome { commit, used: true };
                    }
                    KeyKind::Space if m.shift => return Outcome { commit: self.drop_word(), used: false },
                    // Inside a number (no letters typed), a digit is a digit.
                    KeyKind::Char(c @ '1'..='9')
                        if self.settings().list.number_keys
                            && self.has_list()
                            && self.typed.chars().any(|c| c.is_ascii_alphabetic()) =>
                    {
                        let i = c as usize - '1' as usize;
                        if i < self.view.candidates.len() {
                            return Outcome { commit: self.pick(i, m.private), used: true };
                        }
                    }
                    KeyKind::Space => {
                        let commit = self.finish(m.private);
                        self.prev = Some(commit.clone()).filter(|w| !w.is_empty());
                        if !m.private {
                            self.show_next(&commit);
                        }
                        return Outcome { commit, used: false };
                    }
                    _ if (forward || back) && self.has_list() => {
                        self.move_highlight(forward);
                        return used();
                    }
                    _ => {}
                }
            }
        }
        if !m.ctrl && !m.alt {
            if let KeyKind::Char(c) = kind {
                let highlighted = self.view.selected;
                if self.key(c, highlighted) {
                    return used();
                }
            }
        }
        // Shortcuts and keys Kolom does not take: type the word, the app gets the key.
        let commit = self.finish(m.private);
        self.prev = None;
        Outcome { commit, used: false }
    }

    /// Type the highlighted word, if a word is open, and end it.
    pub fn finish(&mut self, private: bool) -> String {
        if self.view.next {
            self.view = Default::default();
            return String::new();
        }
        let i = self.view.selected;
        self.commit_with(i, !private)
    }

    /// Type shown candidate `index` (a mouse click).
    pub fn pick(&mut self, index: usize, private: bool) -> String {
        if self.view.next {
            if index >= self.view.candidates.len() {
                return String::new();
            }
            return self.type_next(index, true, Mods { private, ..Default::default() }).commit;
        }
        self.commit_with(index, !private)
    }

    /// True when Kolom shows something: an open word (later also other lists).
    pub fn busy(&self) -> bool {
        self.in_session() || self.english.is_some() || self.view.next
    }

    /// The next-word list. None: the list closed and the key goes on as normal.
    fn handle_next(&mut self, kind: KeyKind, m: Mods) -> Option<Outcome> {
        let n = self.view.candidates.len();
        let entered = self.view.selected < n;
        if !m.ctrl && !m.alt {
            match kind {
                KeyKind::Tab | KeyKind::Down if !entered => {
                    self.view.selected = 0;
                    return Some(used());
                }
                KeyKind::Tab | KeyKind::Down | KeyKind::Right if entered => {
                    self.view.selected = (self.view.selected + 1) % n;
                    return Some(used());
                }
                KeyKind::Left | KeyKind::Up if entered => {
                    self.view.selected = (self.view.selected + n - 1) % n;
                    return Some(used());
                }
                KeyKind::Space if entered => return Some(self.type_next(self.view.selected, false, m)),
                KeyKind::Enter if entered => return Some(self.type_next(self.view.selected, true, m)),
                KeyKind::Escape => {
                    self.view = Default::default();
                    return Some(used());
                }
                // Only inside the list: right after a word, a digit is a digit.
                KeyKind::Char(c @ '1'..='9') if entered && self.settings().list.number_keys => {
                    let i = c as usize - '1' as usize;
                    if i < n {
                        return Some(self.type_next(i, true, m));
                    }
                }
                _ => {}
            }
        }
        self.view = Default::default();
        None
    }
    
    /// Type a word from the next-word list. `add_space`: type the space too
    /// (Enter and number keys); Space passes its own space to the app.
    fn type_next(&mut self, i: usize, add_space: bool, m: Mods) -> Outcome {
        let word = self.view.candidates[i].clone();
        if self.settings().typing.learn && !m.private {
            self.count(&word);
        }
        self.view = Default::default();
        self.prev = Some(word.clone());
        self.show_next(&word);
        if add_space {
            Outcome { commit: format!("{word} "), used: true }
        } else {
            Outcome { commit: word, used: false }
        }
    }

    /// `\` English mode: the text after the `\`, typed as is.
    fn handle_english(&mut self, mut text: String, kind: KeyKind, m: Mods) -> Outcome {
        if m.ctrl || m.alt {
            if kind == KeyKind::Backspace && m.ctrl && !m.alt {
                self.show_english(String::new());
                return used();
            }
            self.view = Default::default();
            return Outcome { commit: text, used: false };
        }
        match kind {
            KeyKind::Char('\\') if text.is_empty() => {
                self.view = Default::default();
                Outcome { commit: "\\".into(), used: true }
            }
            KeyKind::Char(c) => {
                text.push(c);
                self.show_english(text);
                used()
            }
            KeyKind::Backspace => {
                if text.pop().is_some() {
                    self.show_english(text);
                } else {
                    self.view = Default::default();
                }
                used()
            }
            KeyKind::Escape => {
                self.view = Default::default();
                used()
            }
            KeyKind::Enter => {
                self.view = Default::default();
                Outcome { commit: text, used: true }
            }
            _ => {
                self.view = Default::default();
                Outcome { commit: text, used: false }
            }
        }
    }

    fn show_english(&mut self, text: String) {
        // The preedit is what an app types on focus out: no `\` in it.
        self.view = crate::session::View::lonely_text(text.clone(), format!("\\{text}"));
        self.english = Some(text);
    }

    fn drop_word(&mut self) -> String {
        let typed = self.typed.clone();
        self.reset();
        typed
    }

    fn has_list(&self) -> bool {
        !self.view.lonely && !self.view.candidates.is_empty()
    }

    fn move_highlight(&mut self, forward: bool) {
        let n = self.view.candidates.len();
        self.view.selected = if forward { (self.view.selected + 1) % n } else { (self.view.selected + n - 1) % n };
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::session::tests::session_with;

    const NONE: Mods = Mods { shift: false, ctrl: false, alt: false, private: false };
    const SHIFT: Mods = Mods { shift: true, ..NONE };
    const CTRL: Mods = Mods { ctrl: true, ..NONE };
    const ALT: Mods = Mods { alt: true, ..NONE };
    const PRIVATE: Mods = Mods { private: true, ..NONE };

    pub(crate) fn typ(s: &mut Session, text: &str) {
        for c in text.chars() {
            assert!(s.handle(KeyKind::Char(c), NONE).used, "{c:?}");
        }
    }

    fn out(commit: &str, used: bool) -> Outcome {
        Outcome { commit: commit.into(), used }
    }

    #[test]
    fn space_types_the_word_and_passes() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Space, NONE), out("আমি", false));
        assert!(!s.in_session(), "the word is done; only the next-word list may show");
    }

    #[test]
    fn space_with_no_word_just_passes() {
        let (_d, mut s) = session_with("");
        assert_eq!(s.handle(KeyKind::Space, NONE), out("", false));
    }

    #[test]
    fn enter_types_the_word_and_is_used() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Enter, SHIFT), out("আমি", true));
    }

    #[test]
    fn enter_types_english_when_enter_commits_is_off() {
        let (_d, mut s) = session_with("[list]\nenter_commits = false\n");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Enter, NONE), out("ami", true));
    }

    #[test]
    fn escape_drops_the_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Escape, NONE), out("", true));
        assert!(!s.busy());
    }

    #[test]
    fn backspace_removes_a_letter_even_with_shift() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "amr");
        assert_eq!(s.handle(KeyKind::Backspace, SHIFT), out("", true));
        typ(&mut s, "i");
        assert_eq!(s.handle(KeyKind::Space, NONE), out("আমি", false));
    }

    #[test]
    fn ctrl_backspace_removes_the_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Backspace, CTRL), out("", true));
        assert!(!s.busy());
    }

    #[test]
    fn arrows_and_tab_move_the_highlight_and_wrap() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "proshno");
        let n = s.view().candidates.len();
        assert_eq!(s.view().selected, 0);
        assert!(s.handle(KeyKind::Right, NONE).used);
        assert!(s.handle(KeyKind::Tab, NONE).used);
        assert_eq!(s.view().selected, 2);
        assert_eq!(s.view().preedit(), s.view().candidates[2]);
        assert!(s.handle(KeyKind::Tab, SHIFT).used);
        assert!(s.handle(KeyKind::Left, NONE).used);
        assert!(s.handle(KeyKind::Up, NONE).used);
        assert_eq!(s.view().selected, n - 1);
        assert!(s.handle(KeyKind::Down, NONE).used);
        assert_eq!(s.view().selected, 0);
    }

    #[test]
    fn space_types_the_highlighted_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "proshno");
        s.handle(KeyKind::Right, NONE);
        s.handle(KeyKind::Right, NONE);
        assert_eq!(s.handle(KeyKind::Space, NONE), out("পরশন", false));
    }

    #[test]
    fn shortcuts_type_the_word_then_pass() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Char('c'), CTRL), out("আমি", false));
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Char('x'), ALT), out("আমি", false));
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Backspace, ALT), out("আমি", false));
    }

    #[test]
    fn unknown_keys_type_the_word_then_pass() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Other, NONE), out("আমি", false));
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Char('é'), NONE), out("আমি", false));
    }

    #[test]
    fn keys_with_no_word_pass() {
        let (_d, mut s) = session_with("");
        for k in [KeyKind::Enter, KeyKind::Escape, KeyKind::Backspace, KeyKind::Tab, KeyKind::Left, KeyKind::Delete] {
            assert_eq!(s.handle(k, NONE), out("", false), "{k:?}");
        }
    }

    #[test]
    fn private_fields_learn_nothing() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "proshno");
        s.handle(KeyKind::Right, NONE);
        s.handle(KeyKind::Right, NONE);
        assert_eq!(s.handle(KeyKind::Space, PRIVATE), out("পরশন", false));
        assert!(!s.paths.learned_file().exists());
    }

    #[test]
    fn pick_and_finish() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "proshno");
        assert_eq!(s.pick(2, false), "পরশন");
        typ(&mut s, "ami");
        assert_eq!(s.finish(true), "আমি");
        assert_eq!(s.finish(false), "");
    }
    #[test]
    fn shift_space_types_the_english_letters() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Space, SHIFT), out("ami", false));
        assert!(!s.paths.learned_file().exists());
    }

    #[test]
    fn backslash_starts_an_english_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "\\Hello");
        assert!(s.busy());
        assert!(s.view().lonely);
        assert_eq!(s.view().preedit(), "Hello");
        assert_eq!(s.view().aux, "\\Hello");
        assert_eq!(s.handle(KeyKind::Space, NONE), out("Hello", false));
        assert!(!s.busy());
        typ(&mut s, "\\ok");
        assert_eq!(s.handle(KeyKind::Enter, NONE), out("ok", true));
    }

    #[test]
    fn two_backslashes_type_one() {
        let (_d, mut s) = session_with("");
        assert!(s.handle(KeyKind::Char('\\'), NONE).used);
        assert_eq!(s.handle(KeyKind::Char('\\'), NONE), out("\\", true));
        assert!(!s.busy());
    }

    #[test]
    fn backslash_backspace_past_start_ends() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "\\a");
        assert!(s.handle(KeyKind::Backspace, NONE).used);
        assert_eq!(s.view().preedit(), "");
        assert_eq!(s.view().aux, "\\");
        assert!(s.handle(KeyKind::Backspace, NONE).used);
        assert!(!s.busy());
        assert_eq!(s.handle(KeyKind::Space, NONE), out("", false));
    }

    #[test]
    fn backslash_escape_drops_and_shortcut_types() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "\\ab");
        assert_eq!(s.handle(KeyKind::Escape, NONE), out("", true));
        typ(&mut s, "\\ab");
        assert_eq!(s.handle(KeyKind::Char('v'), CTRL), out("ab", false));
    }

    #[test]
    fn number_keys_pick_when_on() {
        let (_d, mut s) = session_with("[list]\nnumber_keys = true\n");
        typ(&mut s, "proshno");
        assert_eq!(s.handle(KeyKind::Char('3'), NONE), out("পরশন", true));
    }

    #[test]
    fn number_keys_type_digits_inside_a_number() {
        let (_d, mut s) = session_with("[list]\nnumber_keys = true\n");
        for c in "330".chars() {
            assert!(s.handle(KeyKind::Char(c), NONE).used);
        }
        assert_eq!(s.view().preedit(), "৩৩০", "{:?}", s.view().candidates);
    }

    #[test]
    fn number_keys_off_type_digits() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert!(s.handle(KeyKind::Char('3'), NONE).used);
        assert!(s.view().preedit().ends_with('৩'), "{:?}", s.view().preedit());
    }

    #[test]
    fn number_beyond_list_types_digit() {
        let (_d, mut s) = session_with("[list]\nnumber_keys = true\nsize = 3\n");
        typ(&mut s, "proshno");
        assert!(s.handle(KeyKind::Char('9'), NONE).used);
        assert!(s.busy());
        assert!(s.view().preedit().ends_with('৯'), "{:?}", s.view().preedit());
    }
    #[test]
    fn typing_a_word_counts_it() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert_eq!(s.stats().words["আমি"].count, 2);
        let on_disk = crate::stats::Stats::read(&s.paths.stats_file());
        assert_eq!(on_disk.words["আমি"].count, 2);
    }

    #[test]
    fn private_and_learning_off_count_nothing() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, PRIVATE);
        assert!(s.stats().words.is_empty());
        let (_d, mut s) = session_with("[typing]\nlearn = false\n");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert!(s.stats().words.is_empty());
    }

    #[test]
    fn ctrl_delete_forgets_the_highlighted_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "proshno");
        s.handle(KeyKind::Right, NONE);
        s.handle(KeyKind::Right, NONE);
        s.handle(KeyKind::Space, NONE); // learn পরশন
        typ(&mut s, "proshno");
        assert_eq!(s.view().preedit(), "পরশন");
        assert_eq!(s.handle(KeyKind::Delete, CTRL), out("", true));
        assert!(s.busy(), "the word stays open");
        assert_eq!(s.view().preedit(), "প্রশ্ন", "riti's own first word again");
        assert!(!s.stats().words.contains_key("পরশন"));
        assert!(!std::fs::read_to_string(s.paths.learned_file()).unwrap().contains("পরশন"));
    }

    #[test]
    fn ctrl_delete_on_english_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "proshno");
        for _ in 0..s.view().candidates.len() - 1 {
            s.handle(KeyKind::Right, NONE);
        }
        assert_eq!(s.view().preedit(), "proshno");
        assert_eq!(s.handle(KeyKind::Delete, CTRL), out("", true));
        assert!(s.busy());
    }

    #[test]
    fn stats_edited_outside_are_read_between_words() {
        let (_d, mut s) = session_with("");
        let mut other = crate::stats::Stats::default();
        other.record("তুমি", 1);
        other.write(&s.paths.stats_file()).unwrap();
        typ(&mut s, "ami");
        assert!(s.stats().words.contains_key("তুমি"));
    }
    #[test]
    fn kolom_finds_words_riti_lacks() {
        // A wordfreq word that is not in riti's list: found by Kolom's own search.
        let (_d, mut s) = session_with("");
        typ(&mut s, "lokdaun");
        assert!(s.view().candidates.iter().any(|w| w == "লকডাউন"), "{:?}", s.view().candidates);
    }

    #[test]
    fn near_spellings_find_the_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "bangala");
        assert!(s.view().candidates.iter().any(|w| w == "বাংলা"), "{:?}", s.view().candidates);
        let (_d, mut s) = session_with("[suggestions]\nnear_spellings = false\n");
        typ(&mut s, "bangala");
        assert!(!s.view().candidates.iter().any(|w| w == "বাংলা"), "{:?}", s.view().candidates);
    }

    #[test]
    fn kolom_only_word_commits_and_counts() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "lokdaun");
        let i = s.view().candidates.iter().position(|w| w == "লকডাউন").unwrap();
        assert_eq!(s.pick(i, false), "লকডাউন");
        assert_eq!(s.stats().words["লকডাউন"].count, 1);
        assert!(!s.busy());
    }

    #[test]
    fn picked_words_move_up() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "kotha");
        let words = s.view().candidates.clone();
        // A riti word: riti's last pick sets the highlight (spec §3.2).
        let riti = s.view().riti_index.clone();
        let target = (1..words.len()).rev().find(|&i| words[i] != "kotha" && riti[i].is_some()).unwrap();
        let word = words[target].clone();
        s.handle(KeyKind::Escape, NONE);
        for _ in 0..8 {
            typ(&mut s, "kotha");
            let i = s.view().candidates.iter().position(|w| *w == word).unwrap();
            s.pick(i, false);
        }
        typ(&mut s, "kotha");
        let now = s.view().candidates.iter().position(|w| *w == word).unwrap();
        // The spec's weights: 8 picks move a word up; riti's highlight then
        // makes it the word Space types.
        assert!(now < target, "{word} still at {now}: {:?}", s.view().candidates);
        assert_eq!(s.view().selected, now, "the picked word is highlighted");
    }
    #[test]
    fn space_shows_next_words_without_a_highlight() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        assert_eq!(s.handle(KeyKind::Space, NONE), out("আমি", false));
        assert!(s.busy());
        assert!(s.view().next);
        assert!(!s.view().candidates.is_empty());
        assert_eq!(s.view().selected, s.view().candidates.len(), "no highlight");
        assert_eq!(s.view().preedit(), "");
    }

    #[test]
    fn tab_enters_the_next_list_and_space_types() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        let first = s.view().candidates[0].clone();
        assert!(s.handle(KeyKind::Tab, NONE).used);
        assert_eq!(s.view().selected, 0);
        assert_eq!(s.handle(KeyKind::Space, NONE), out(&first, false));
        assert!(s.view().next, "next words for the new word");
    }

    #[test]
    fn enter_in_next_list_types_word_and_space() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        let first = s.view().candidates[0].clone();
        s.handle(KeyKind::Down, NONE);
        assert_eq!(s.handle(KeyKind::Enter, NONE), out(&format!("{first} "), true));
    }

    #[test]
    fn a_letter_closes_the_next_list_and_starts_a_word() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert!(s.handle(KeyKind::Char('t'), NONE).used);
        assert!(!s.view().next);
        assert!(s.in_session());
    }

    #[test]
    fn other_keys_close_the_next_list_and_pass() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert_eq!(s.handle(KeyKind::Space, NONE), out("", false));
        assert!(!s.busy());
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert_eq!(s.handle(KeyKind::Escape, NONE), out("", true));
        assert!(!s.busy());
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert_eq!(s.handle(KeyKind::Left, NONE), out("", false));
        assert!(!s.busy());
    }

    #[test]
    fn no_next_list_when_off_or_private() {
        let (_d, mut s) = session_with("[suggestions]\nnext_word = false\n");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert!(!s.busy());
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, PRIVATE);
        assert!(!s.busy());
    }

    #[test]
    fn number_keys_pick_from_the_next_list() {
        let (_d, mut s) = session_with("[list]\nnumber_keys = true\n");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        let second = s.view().candidates[1].clone();
        s.handle(KeyKind::Down, NONE);
        assert_eq!(s.handle(KeyKind::Char('2'), NONE), out(&format!("{second} "), true));
    }

    #[test]
    fn finish_on_next_list_types_nothing() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert_eq!(s.finish(false), "");
        assert!(!s.busy());
    }

    fn learned(s: &Session, json: &str) {
        std::fs::create_dir_all(&s.paths.data_dir).unwrap();
        std::fs::write(s.paths.learned_file(), json).unwrap();
    }

    #[test]
    fn short_list_keeps_the_remembered_word_highlighted() {
        let (_d, mut s) = session_with("[list]\nsize = 3\n");
        // riti's own spelling of বাড়ি: precomposed ড় (U+09DC).
        let bari = "\u{09ac}\u{09be}\u{09dc}\u{09bf}";
        learned(&s, &format!(r#"{{"bari":"{bari}"}}"#));
        s.sync();
        typ(&mut s, "bari");
        assert_eq!(s.view().preedit(), bari, "{:?}", s.view().candidates);
        assert!(s.view().candidates.len() <= 3);
    }

    #[test]
    fn remembered_english_word_stays_highlighted() {
        let (_d, mut s) = session_with("");
        learned(&s, r#"{"proshno":"proshno"}"#);
        s.sync();
        typ(&mut s, "proshno");
        assert_eq!(s.view().preedit(), "proshno", "{:?}", s.view().candidates);
    }

    #[test]
    fn digit_after_a_word_types_a_digit() {
        let (_d, mut s) = session_with("[list]\nnumber_keys = true\n");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        assert!(s.view().next);
        assert!(s.handle(KeyKind::Char('2'), NONE).used);
        assert!(!s.view().next);
        assert!(s.view().candidates.iter().any(|w| w == "২"), "{:?}", s.view().candidates);
    }

    #[test]
    fn digit_picks_once_inside_the_next_list() {
        let (_d, mut s) = session_with("[list]\nnumber_keys = true\n");
        typ(&mut s, "ami");
        s.handle(KeyKind::Space, NONE);
        let second = s.view().candidates[1].clone();
        s.handle(KeyKind::Tab, NONE);
        assert_eq!(s.handle(KeyKind::Char('2'), NONE), out(&format!("{second} "), true));
    }

    #[test]
    fn ctrl_delete_forgets_only_this_input() {
        let (_d, mut s) = session_with("");
        learned(&s, r#"{"ami":"আমি","amee":"আমি"}"#);
        s.sync();
        typ(&mut s, "ami");
        assert_eq!(s.view().preedit(), "আমি");
        s.handle(KeyKind::Delete, CTRL);
        let picks = crate::files::read_map(&s.paths.learned_file());
        assert!(!picks.contains_key("ami"));
        assert_eq!(picks.get("amee").map(String::as_str), Some("আমি"), "other inputs keep their pick");
    }

    #[test]
    fn english_mode_preedit_has_no_backslash() {
        let (_d, mut s) = session_with("");
        typ(&mut s, "\\Hi");
        assert_eq!(s.view().preedit(), "Hi");
        assert!(s.view().aux.starts_with('\\'), "{:?}", s.view().aux);
    }
}
