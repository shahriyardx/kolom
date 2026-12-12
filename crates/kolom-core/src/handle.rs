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
        if self.in_session() && !m.alt {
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
                    KeyKind::Space => return Outcome { commit: self.finish(m.private), used: false },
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
        Outcome { commit: self.finish(m.private), used: false }
    }

    /// Type the highlighted word, if a word is open, and end it.
    pub fn finish(&mut self, private: bool) -> String {
        let i = self.view.selected;
        self.commit_with(i, !private)
    }

    /// Type shown candidate `index` (a mouse click).
    pub fn pick(&mut self, index: usize, private: bool) -> String {
        self.commit_with(index, !private)
    }

    /// True when Kolom shows something: an open word (later also other lists).
    pub fn busy(&self) -> bool {
        self.in_session()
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
mod tests {
    use super::*;
    use crate::session::tests::session_with;

    const NONE: Mods = Mods { shift: false, ctrl: false, alt: false, private: false };
    const SHIFT: Mods = Mods { shift: true, ..NONE };
    const CTRL: Mods = Mods { ctrl: true, ..NONE };
    const ALT: Mods = Mods { alt: true, ..NONE };
    const PRIVATE: Mods = Mods { private: true, ..NONE };

    fn typ(s: &mut Session, text: &str) {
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
        assert!(!s.busy());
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
}
