use crate::emoji::is_emoji;
use crate::files::{quarantine_if_broken, stamp, Stamp};
use crate::keys::riti_key;
use crate::settings::{self, Settings};
use crate::files::now_secs;
use crate::{rank, Paths, Stats, Status};
use riti::context::RitiContext;
use riti::suggestion::Suggestion;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// What the bridge shows: riti's suggestions after the emoji filter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    /// Shown candidates. Each is also the preedit text for that candidate.
    pub candidates: Vec<String>,
    /// The highlighted candidate, as an index into `candidates`.
    pub selected: usize,
    /// The typed English text, shown above the list.
    pub aux: String,
    /// True when there is one suggestion and no list (show_list is off).
    pub lonely: bool,
    /// For each shown candidate, its index in riti's own list.
    pub(crate) riti_index: Vec<Option<usize>>,
    /// True for the next-word list shown after Space (no preedit).
    pub next: bool,
}

/// One typing session: one riti context plus everything Kolom adds around it.
pub struct Session {
    pub(crate) paths: Paths,
    settings: Settings,
    ctx: RitiContext,
    status: Status,
    pub(crate) view: View,
    // What the user typed in this word. riti has no auxiliary text when the
    // list is off, and Enter with enter_commits = false must type this.
    pub(crate) typed: String,
    /// `\` English mode: the text after the `\`.
    pub(crate) english: Option<String>,
    /// The word typed before this one (for next-word order and suggestions).
    pub(crate) prev: Option<String>,
    /// False when the data folder cannot be written: riti's learning would panic.
    can_learn: bool,
    /// Times riti's learning panicked anyway.
    pub(crate) learn_failures: u32,
    // Last seen file stamps, to spot outside changes (Task 6).
    config_stamp: Stamp,
    learned_stamp: Stamp,
    autocorrect_stamp: Stamp,
    stats: Stats,
    stats_stamp: Stamp,
    // How many times the riti context was rebuilt. Tests read it.
    rebuilds: u64,
}

/// True when a file can be made in `dir` (made if missing).
fn dir_writable(dir: &std::path::Path) -> bool {
    let test = dir.join(".kolom-write-test");
    let ok = std::fs::create_dir_all(dir).is_ok() && std::fs::write(&test, b"").is_ok();
    let _ = std::fs::remove_file(&test);
    ok
}

/// Kolom adds its own word to the list only from this frequency class up.
/// Real words are mostly 100+; misspellings and fragments are lower.
const MIN_OWN_FREQUENCY: u8 = 100;

impl View {
    /// A view with one word and no list.
    pub(crate) fn lonely_text(text: String, aux: String) -> View {
        View { candidates: vec![text], selected: 0, aux, lonely: true, riti_index: vec![None], next: false }
    }
    /// The text shown in the app, underlined: the highlighted candidate.
    pub fn preedit(&self) -> &str {
        if self.next {
            return "";
        }
        self.candidates.get(self.selected).map(String::as_str).unwrap_or("")
    }
}

impl Session {
    pub fn new(paths: Paths) -> Session {
        let can_learn = dir_writable(&paths.data_dir);
        let _ = std::fs::create_dir_all(&paths.data_dir);
        let mut status = Status::read(&paths.status_file());
        let settings = match settings::load(&paths.config_file) {
            Ok(s) => {
                status.settings_error = None;
                s
            }
            Err(e) => {
                status.settings_error = Some(e);
                Settings::default()
            }
        };
        for file in [paths.learned_file(), paths.autocorrect_file()] {
            if let Some(moved) = quarantine_if_broken(&file) {
                status.moved_files.push(moved.display().to_string());
            }
        }
        status.write(&paths.status_file());
        let ctx = RitiContext::new_with_config(&settings.riti_config(&paths.data_dir));
        Session {
            config_stamp: stamp(&paths.config_file),
            learned_stamp: stamp(&paths.learned_file()),
            autocorrect_stamp: stamp(&paths.autocorrect_file()),
            stats: Stats::read(&paths.stats_file()),
            stats_stamp: stamp(&paths.stats_file()),
            paths,
            settings,
            ctx,
            status,
            view: View::default(),
            typed: String::new(),
            english: None,
            prev: None,
            can_learn,
            learn_failures: 0,
            rebuilds: 0,
        }
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn in_session(&self) -> bool {
        self.ctx.ongoing_input_session()
    }

    /// Feed one typed character. `highlighted` is the shown index the user
    /// has highlighted now. Returns false when riti does not take the
    /// character; the bridge then lets the app have the key.
    pub fn key(&mut self, c: char, highlighted: usize) -> bool {
        let Some(key) = riti_key(c) else { return false };
        if !self.in_session() {
            self.typed.clear();
            self.sync();
        }
        self.typed.push(c);
        let riti_selected = self.view.riti_index.get(highlighted).copied().flatten().unwrap_or(0);
        let s = self.ctx.get_suggestion_for_key(key, 0, riti_selected.min(255) as u8);
        self.set_view(&s);
        true
    }

    /// Backspace inside the open word. Returns false when no word is open.
    pub fn backspace(&mut self, ctrl: bool) -> bool {
        if !self.in_session() {
            return false;
        }
        if ctrl {
            self.typed.clear();
        } else {
            self.typed.pop();
        }
        let s = self.ctx.backspace_event(ctrl);
        if s.is_empty() || !self.in_session() {
            self.view = View::default();
        } else {
            self.set_view(&s);
        }
        true
    }

    /// Type the shown candidate `shown` (or the selected one if `shown` is out
    /// of range), learn the choice, and end the word. Returns the text.
    pub fn commit(&mut self, shown: usize) -> String {
        self.commit_with(shown, true)
    }

    /// Like `commit`, but learns nothing. For password and private fields.
    pub fn commit_private(&mut self, shown: usize) -> String {
        self.commit_with(shown, false)
    }

    pub(crate) fn commit_with(&mut self, shown: usize, learn: bool) -> String {
        if let Some(text) = self.english.take() {
            self.view = View::default();
            return text;
        }
        if !self.in_session() {
            self.view = View::default();
            return String::new();
        }
        let shown = if shown < self.view.candidates.len() { shown } else { self.view.selected };
        let text = self.view.candidates.get(shown).cloned().unwrap_or_default();
        let riti_index = self.view.riti_index.get(shown).copied().flatten();
        // riti saves learned words with unwrap(): a read-only data dir panics.
        // The text must still be typed.
        if !learn || !self.settings.typing.learn {
            self.ctx.finish_input_session();
            self.view = View::default();
            self.typed.clear();
            return text;
        }
        if !self.can_learn {
            // A read-only data folder: riti would panic. Say so once.
            self.ctx.finish_input_session();
            if self.status.engine_error.is_none() {
                self.note_engine_error("Kolom cannot save learned words: the data folder is read-only.".into());
            }
            self.view = View::default();
            self.typed.clear();
            return text;
        }
        let ctx = &self.ctx;
        let Some(riti_index) = riti_index else {
            // Kolom's own word: riti has nothing to learn.
            self.ctx.finish_input_session();
            self.count(&text);
            self.view = View::default();
            self.typed.clear();
            return text;
        };
        if catch_unwind(AssertUnwindSafe(|| ctx.candidate_committed(riti_index))).is_err() {
            self.learn_failures += 1;
            self.ctx.finish_input_session();
            self.note_engine_error("Could not save learned words.".into());
        }
        // riti may have just written the learned-words file: that is our own change.
        self.learned_stamp = stamp(&self.paths.learned_file());
        self.count(&text);
        self.view = View::default();
        self.typed.clear();
        text
    }

    /// After a word is typed with Space: words that often come next.
    pub(crate) fn show_next(&mut self, word: &str) {
        if !self.settings.suggestions.next_word || word.is_empty() {
            return;
        }
        let words: Vec<String> = crate::words::next_words(word, 5).iter().map(|w| self.localize(w)).collect();
        if words.is_empty() {
            return;
        }
        let n = words.len();
        self.view = View { candidates: words, selected: n, aux: String::new(), lonely: false, riti_index: vec![None; n], next: true };
    }

    #[cfg(test)]
    pub(crate) fn sync_now_for_tests(&mut self) {
        self.can_learn = dir_writable(&self.paths.data_dir);
    }

    /// Count a typed word in the stats file (only when learning).
    pub(crate) fn count(&mut self, word: &str) {
        if word.is_empty() {
            return;
        }
        self.stats.record(word, now_secs());
        let _ = self.stats.write(&self.paths.stats_file());
        self.stats_stamp = stamp(&self.paths.stats_file());
    }

    /// Ctrl+Delete: forget the highlighted word — its stats and every riti
    /// pick of it — then show the same typed letters again.
    pub(crate) fn forget_highlighted(&mut self) {
        let Some(word) = self.view.candidates.get(self.view.selected).cloned() else { return };
        if self.stats.words.remove(&word).is_some() {
            let _ = self.stats.write(&self.paths.stats_file());
            self.stats_stamp = stamp(&self.paths.stats_file());
        }
        let learned = self.paths.learned_file();
        let mut picks = crate::files::read_map(&learned);
        // Only this input's pick: the same word may be the pick for others.
        if picks.get(&self.typed) == Some(&word) {
            picks.remove(&self.typed);
            let _ = crate::files::write_map(&learned, &picks);
        }
        // riti keeps its own copy of the picks: rebuild it, then retype.
        let typed = std::mem::take(&mut self.typed);
        self.ctx.finish_input_session();
        self.learned_stamp = None; // forces sync() to rebuild riti
        for c in typed.chars() {
            self.key(c, 0);
        }
    }

    /// Drop the open word without typing anything.
    pub fn reset(&mut self) {
        if self.in_session() {
            self.ctx.finish_input_session();
        }
        self.view = View::default();
        self.typed.clear();
        self.english = None;
        self.prev = None;
    }

    /// Record an engine problem for the settings app.
    pub fn note_engine_error(&mut self, message: String) {
        self.status.engine_error = Some(message);
        self.status.engine_error_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|d| d.as_secs());
        self.status.write(&self.paths.status_file());
    }

    /// Pick up outside changes to the settings and data files.
    /// Called only between words, so a change never applies mid-word.
    /// Any change rebuilds the riti context: measured at 3 ms, and always right.
    pub fn sync(&mut self) {
        let mut changed = false;

        let stats_stamp = stamp(&self.paths.stats_file());
        if stats_stamp != self.stats_stamp {
            self.stats = Stats::read(&self.paths.stats_file());
            self.stats_stamp = stamp(&self.paths.stats_file());
        }

        let config_stamp = stamp(&self.paths.config_file);
        if config_stamp != self.config_stamp {
            self.config_stamp = config_stamp;
            match settings::load(&self.paths.config_file) {
                Ok(s) => {
                    self.settings = s;
                    self.status.settings_error = None;
                }
                Err(e) => self.status.settings_error = Some(e),
            }
            changed = true;
        }

        for (file, last) in [
            (self.paths.autocorrect_file(), &mut self.autocorrect_stamp),
            (self.paths.learned_file(), &mut self.learned_stamp),
        ] {
            if stamp(&file) != *last {
                if let Some(moved) = quarantine_if_broken(&file) {
                    self.status.moved_files.push(moved.display().to_string());
                }
                *last = stamp(&file);
                changed = true;
            }
        }

        if changed {
            self.status.write(&self.paths.status_file());
            let config = self.settings.riti_config(&self.paths.data_dir);
            self.ctx = RitiContext::new_with_config(&config);
            self.rebuilds += 1;
            self.can_learn = dir_writable(&self.paths.data_dir);
        }
    }

    /// The typing switches: English digits, dari, taka.
    fn localize(&self, word: &str) -> String {
        let t = &self.settings.typing;
        word.chars()
            .map(|c| match c {
                '০'..='৯' if t.english_digits => char::from(b'0' + (c as u32 - '০' as u32) as u8),
                '।' if !t.dari => '.',
                '৳' if !t.taka => '$',
                c => c,
            })
            .collect()
    }

    fn set_view(&mut self, s: &Suggestion) {
        if s.is_lonely() {
            self.view = View {
                candidates: vec![self.localize(s.get_lonely_suggestion())],
                selected: 0,
                aux: self.typed.clone(),
                lonely: true,
                riti_index: vec![Some(0)],
                next: false,
            };
            return;
        }
        let all = s.get_suggestions();
        let keep_emoji = self.settings.suggestions.emoji;
        let (mut candidates, mut riti_index): (Vec<String>, Vec<Option<usize>>) = all
            .iter()
            .enumerate()
            .filter(|(_, w)| keep_emoji || !is_emoji(w))
            .map(|(i, w)| (w.clone(), Some(i)))
            .unzip();
        if candidates.is_empty() {
            // Only emoji: show them rather than an empty list that types nothing.
            candidates = all.to_vec();
            riti_index = (0..all.len()).map(Some).collect();
        }
        // riti's list, then Kolom's own finds that riti does not have.
        let mut cands: Vec<rank::Cand> = candidates
            .into_iter()
            .zip(riti_index)
            .enumerate()
            .map(|(pos, (w, i))| rank::Cand { word: w, riti: i, closeness: (1.0 - 0.1 * pos as f32).max(0.3) })
            .collect();
        let typed = self.typed.clone();
        let extra = |input: &str, closeness: f32, cands: &mut Vec<rank::Cand>| {
            let mut found: Vec<String> = crate::avro::search(input)
                .into_iter()
                .filter(|w| !cands.iter().any(|c| crate::words::norm(&c.word) == crate::words::norm(w)))
                // Rare words and a trailing ঃ (a colon in the source text) are noise.
                .filter(|w| crate::words::frequency(w) >= MIN_OWN_FREQUENCY && !w.ends_with('ঃ'))
                .collect();
            found.sort_by_key(|w| std::cmp::Reverse(crate::words::frequency(w)));
            for w in found.into_iter().take(5) {
                cands.push(rank::Cand { word: w, riti: None, closeness });
            }
        };
        extra(&typed, 0.8, &mut cands);
        if self.settings.suggestions.near_spellings {
            for v in rank::variants(&typed) {
                extra(&v, 0.56, &mut cands);
            }
        }
        let mut cands = rank::order(cands, &typed, self.prev.as_deref(), &self.stats);
        let riti_first = cands.first().map(|c| self.localize(&c.word));
        let (pre, word, post) = split_punctuation(&typed);
        let mut english: Vec<String> = Vec::new();
        let mut english_first = false;
        if let Some(e) = crate::english::lookup(word).filter(|_| self.settings.suggestions.english) {
            // riti writes the typed punctuation the same way in every word:
            // copy it from its first word (love. → লভে।, so লাভ।).
            let first: Vec<char> = cands.first().map_or(Vec::new(), |c| c.word.chars().collect());
            let (np, nq) = (pre.chars().count(), post.chars().count());
            let (pre_bn, bare, post_bn): (String, String, String) = if first.len() > np + nq {
                let cut = first.len() - nq;
                (first[..np].iter().collect(), first[np..cut].iter().collect(), first[cut..].iter().collect())
            } else {
                (String::new(), first.iter().collect(), String::new())
            };
            let words: Vec<String> = std::iter::once(e.spelling)
                .chain(e.meanings.iter().copied())
                .map(|w| format!("{pre_bn}{w}{post_bn}"))
                .collect();
            // English goes first only over a word that is not common Bangla
            // (love: লভে), never over one a Bangla typist means (ache: আছে).
            let first_freq = crate::words::frequency(&bare);
            english_first = first_freq < MIN_OWN_FREQUENCY
                && crate::words::frequency(e.spelling) > first_freq
                && crate::words::norm(&bare) != crate::words::norm(e.spelling);
            // A short list keeps room for riti's first word and the typed word.
            let max = self.settings.list.size().saturating_sub(2).max(1);
            english = rank::add_english(&mut cands, &words, english_first, max)
                .iter()
                .map(|w| self.localize(w))
                .collect();
        }
        let (candidates, riti_index): (Vec<String>, Vec<Option<usize>>) =
            cands.into_iter().map(|c| (c.word, c.riti)).unzip();

        // Typing switches act on riti's output. Changing a candidate's text
        // can make two the same: keep the first.
        let mut seen = std::collections::HashSet::new();
        let (mut candidates, mut riti_index): (Vec<String>, Vec<Option<usize>>) = candidates
            .into_iter()
            .zip(riti_index)
            .map(|(w, i)| (self.localize(&w), i))
            .filter(|(w, _)| seen.insert(w.clone()))
            .unzip();
        let previous = Some(s.previously_selected_index());
        let size = self.settings.list.size();
        // A short list loses words from the middle, last first. The first
        // word, riti's first word, riti's remembered pick, the English words,
        // and the English word and emoji at the end stay.
        if candidates.len() > size {
            let tail = candidates.iter().rev().take_while(|w| **w == self.typed || is_emoji(w)).count();
            let mut i = candidates.len() - tail;
            while candidates.len() > size && i > 1 {
                i -= 1;
                if riti_index[i] != previous && !english.contains(&candidates[i]) && Some(&candidates[i]) != riti_first.as_ref() {
                    candidates.remove(i);
                    riti_index.remove(i);
                }
            }
            // Still too long (a long tail): drop from the end.
            candidates.truncate(size);
            riti_index.truncate(size);
        }
        let mut selected = riti_index.iter().position(|&i| i == previous).unwrap_or(0);
        // English first and no pick remembered for this word: Space types it.
        if english_first && !crate::files::read_map(&self.paths.learned_file()).contains_key(word) {
            selected = 0;
        }
        let aux = if self.settings.list.show_typed { s.get_auxiliary_text().to_owned() } else { String::new() };
        self.view = View {
            candidates,
            selected,
            aux,
            lonely: false,
            riti_index,
            next: false,
        };
    }
}
/// Typed text split into its leading punctuation, the word, and its trailing
/// punctuation: "love." → ("", "love", ".").
fn split_punctuation(typed: &str) -> (&str, &str, &str) {
    let start = typed.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(typed.len());
    let end = typed.rfind(|c: char| c.is_ascii_alphabetic()).map_or(start, |i| i + 1);
    (&typed[..start], &typed[start..end], &typed[end..])
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::emoji::is_emoji;

    pub(crate) fn session_with(config: &str) -> (tempfile::TempDir, Session) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        std::fs::write(&paths.config_file, config).unwrap();
        (dir, Session::new(paths))
    }

    pub(crate) fn type_word(s: &mut Session, word: &str) {
        for c in word.chars() {
            assert!(s.key(c, s.view().selected), "{c:?}");
        }
    }

    fn first(s: &Session) -> String {
        s.view().candidates[0].clone()
    }

    #[test]
    fn digits_are_bangla_unless_english_digits() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "2025");
        assert_eq!(first(&s), "২০২৫");
        let (_d, mut s) = session_with("[typing]\nenglish_digits = true\n");
        type_word(&mut s, "2025");
        assert_eq!(first(&s), "2025");
    }

    fn list_for(config: &str, typed: &str) -> Vec<String> {
        let (_d, mut s) = session_with(config);
        type_word(&mut s, typed);
        s.view().candidates.clone()
    }

    #[test]
    fn english_word_gives_its_bangla_spelling_and_meaning_first() {
        let c = list_for("", "love");
        assert_eq!(c[..2], ["লাভ", "ভালোবাসা"], "{c:?}");
        assert_eq!(list_for("", "Organization")[0], "অর্গানাইজেশন");
    }

    #[test]
    fn a_more_common_bangla_word_stays_first() {
        // মান (162) is more common in Bangla text than ম্যান (151); riti lists
        // ম্যান 6th, and it moves up to 2nd.
        let c = list_for("", "man");
        assert_eq!(c[..2], ["মান", "ম্যান"], "{c:?}");
    }

    #[test]
    fn avro_capitals_and_plain_bangla_get_no_english() {
        // riti lists টু for tO itself: the list must be the same with English off.
        let off = "[suggestions]\nenglish = false\n";
        assert_eq!(list_for("", "tO"), list_for(off, "tO"));
        assert_eq!(list_for("", "ami")[0], "আমি");
    }

    #[test]
    fn english_word_already_first_shows_once() {
        let c = list_for("", "table");
        assert_eq!(c[0], "টেবিল", "{c:?}");
        assert_eq!(c.iter().filter(|w| *w == "টেবিল").count(), 1, "{c:?}");
    }

    #[test]
    fn english_words_survive_emoji_and_a_short_list() {
        let c = list_for("[suggestions]\nemoji = true\n", "love");
        assert_eq!(c[..2], ["লাভ", "ভালোবাসা"], "{c:?}");
    }

    #[test]
    fn a_short_list_keeps_the_spelling_ritis_first_word_and_the_typed_word() {
        let c = list_for("[list]\nsize = 3\n", "love");
        assert_eq!(c, ["লাভ", "লভে", "love"], "{c:?}");
    }

    #[test]
    fn a_short_list_keeps_a_remembered_pick() {
        let (_d, mut s) = session_with("[list]\nsize = 3\n");
        std::fs::create_dir_all(&s.paths.data_dir).unwrap();
        std::fs::write(s.paths.learned_file(), r#"{"love":"লোভে"}"#).unwrap();
        s.sync();
        type_word(&mut s, "love");
        assert_eq!(s.view().preedit(), "লোভে", "{:?}", s.view().candidates);
    }

    #[test]
    fn english_first_is_highlighted_so_space_types_it() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "love");
        assert_eq!(s.view().preedit(), "লাভ", "{:?}", s.view().candidates);
        let (_d, mut s) = session_with("[suggestions]\nemoji = true\n");
        type_word(&mut s, "love");
        assert_eq!(s.view().preedit(), "লাভ", "{:?}", s.view().candidates);
    }

    #[test]
    fn a_remembered_pick_of_ritis_first_word_beats_english() {
        let (_d, mut s) = session_with("");
        std::fs::create_dir_all(&s.paths.data_dir).unwrap();
        std::fs::write(s.paths.learned_file(), r#"{"love":"লভে"}"#).unwrap();
        s.sync();
        type_word(&mut s, "love");
        assert_eq!(s.view().preedit(), "লভে", "{:?}", s.view().candidates);
    }

    #[test]
    fn common_avro_words_stay_first_and_highlighted() {
        // ache is আছে in Avro; its English spelling rule finds এক, a common word.
        for (typed, bangla) in [("ache", "আছে"), ("era", "এরা"), ("pore", "পরে")] {
            let (_d, mut s) = session_with("");
            type_word(&mut s, typed);
            assert_eq!(s.view().candidates[0], bangla, "{typed}: {:?}", s.view().candidates);
            assert_eq!(s.view().preedit(), bangla, "{typed}");
        }
    }

    #[test]
    fn punctuation_after_an_english_word_keeps_its_bangla_words() {
        let c = list_for("", "love.");
        assert_eq!(c[..2], ["লাভ।", "ভালোবাসা।"], "{c:?}");
    }

    #[test]
    fn english_switch_off_gives_avro_only() {
        let c = list_for("[suggestions]\nenglish = false\n", "love");
        assert_eq!(c[0], "লভে", "{c:?}");
        assert!(!c.iter().any(|w| w == "লাভ"), "{c:?}");
    }

    #[test]
    fn remembered_pick_stays_highlighted_with_english() {
        let (_d, mut s) = session_with("");
        std::fs::create_dir_all(&s.paths.data_dir).unwrap();
        std::fs::write(s.paths.learned_file(), r#"{"love":"লোভে"}"#).unwrap();
        s.sync();
        type_word(&mut s, "love");
        assert_eq!(s.view().preedit(), "লোভে", "{:?}", s.view().candidates);
    }

    #[test]
    fn a_number_comes_before_its_word() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "0");
        assert_eq!(first(&s), "০", "{:?}", s.view().candidates);
        let (_d, mut s) = session_with("[suggestions]\nemoji = true\n");
        type_word(&mut s, "3");
        assert_eq!(first(&s), "৩", "{:?}", s.view().candidates);
        let (_d, mut s) = session_with("[typing]\nenglish_digits = true\n");
        type_word(&mut s, "0");
        assert_eq!(first(&s), "0", "{:?}", s.view().candidates);
    }

    #[test]
    fn full_stop_is_dari_unless_turned_off() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "ami.");
        assert!(first(&s).ends_with('।'), "{:?}", s.view().candidates);
        let (_d, mut s) = session_with("[typing]\ndari = false\n");
        type_word(&mut s, "ami.");
        assert!(first(&s).ends_with('.'), "{:?}", s.view().candidates);
    }

    #[test]
    fn dollar_is_taka_unless_turned_off() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "$");
        assert_eq!(first(&s), "৳");
        let (_d, mut s) = session_with("[typing]\ntaka = false\n");
        type_word(&mut s, "$");
        assert_eq!(first(&s), "$");
    }

    #[test]
    fn learning_off_saves_nothing() {
        let (_d, mut s) = session_with("[typing]\nlearn = false\n");
        type_word(&mut s, "proshno");
        assert_eq!(s.commit(2), "পরশন");
        assert!(!s.paths.learned_file().exists());
    }

    #[test]
    fn english_word_keeps_capital_letters() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "Dhaka");
        assert_eq!(s.view().candidates.last().unwrap(), "Dhaka");
    }

    #[test]
    fn list_size_limits_the_list() {
        let (_d, mut s) = session_with("[list]\nsize = 3\n");
        type_word(&mut s, "proshno");
        assert_eq!(s.view().candidates.len(), 3);
    }

    #[test]
    fn typed_letters_hidden_when_show_typed_is_off() {
        let (_d, mut s) = session_with("[list]\nshow_typed = false\n");
        type_word(&mut s, "proshno");
        assert_eq!(s.view().aux, "");
    }

    #[test]
    fn proshno_has_no_emoji_by_default() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        assert!(s.in_session());
        assert_eq!(s.view().candidates[s.view().selected], "প\u{9cd}রশ\u{9cd}ন");
        assert!(!s.view().candidates.iter().any(|c| is_emoji(c)), "{:?}", s.view().candidates);
        assert_eq!(s.view().aux, "proshno");
        assert!(!s.view().lonely);
    }

    #[test]
    fn emoji_first_words_start_with_the_word() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "manush");
        assert_eq!(s.view().candidates[s.view().selected], "ম\u{9be}ন\u{9c1}ষ");
        s.reset();
        type_word(&mut s, "1");
        assert!(!s.view().candidates.iter().any(|c| is_emoji(c)), "{:?}", s.view().candidates);
    }

    #[test]
    fn emoji_shown_when_turned_on() {
        let (_d, mut s) = session_with("[suggestions]\nemoji = true\n");
        type_word(&mut s, "proshno");
        assert!(s.view().candidates.iter().any(|c| is_emoji(c)));
    }

    #[test]
    fn typing_with_brackets_shows_no_emoji() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "(hasi)");
        assert!(!s.view().candidates.is_empty());
        assert!(!s.view().candidates.iter().any(|c| is_emoji(c)), "{:?}", s.view().candidates);
    }

    #[test]
    fn commit_learns_the_right_word_behind_the_filter() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        // Shown [প্রশ্ন, প্রশ্নও, পরশন, ...]; riti's own list has 3 emoji before পরশন.
        assert_eq!(s.view().candidates[2], "পরশন");
        assert_eq!(s.commit(2), "পরশন");
        assert!(!s.in_session());
        let learned = std::fs::read_to_string(s.paths.learned_file()).unwrap();
        assert!(learned.contains("পরশন"), "{learned}");
        type_word(&mut s, "proshno");
        assert_eq!(s.view().candidates[s.view().selected], "পরশন");
    }

    #[test]
    fn learned_emoji_pick_falls_back_to_the_first_word() {
        let (d, _) = session_with("");
        let paths = Paths::under(d.path());
        std::fs::write(paths.learned_file(), r#"{"proshno":"⁉️"}"#).unwrap();
        let mut s = Session::new(paths);
        type_word(&mut s, "proshno");
        assert_eq!(s.view().selected, 0);
        assert_eq!(s.view().candidates[0], "প\u{9cd}রশ\u{9cd}ন");
    }

    #[test]
    fn show_list_off_gives_one_lonely_word() {
        let (_d, mut s) = session_with("[suggestions]\nshow_list = false\n");
        type_word(&mut s, "ami");
        assert!(s.view().lonely);
        assert_eq!(s.view().candidates, vec!["আমি".to_string()]);
        assert_eq!(s.commit(0), "আমি");
    }

    #[test]
    fn backspace_edits_then_ends_the_word() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "am");
        assert!(s.backspace(false));
        assert!(s.in_session());
        assert_eq!(s.view().aux, "a");
        assert!(s.backspace(false));
        assert!(!s.in_session());
        assert!(s.view().candidates.is_empty());
        assert!(!s.backspace(false), "no word open: the app should get Backspace");
    }

    #[test]
    fn reset_drops_the_word() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "ami");
        s.reset();
        assert!(!s.in_session());
        assert_eq!(s.view(), &View::default());
    }

    #[test]
    fn space_and_unknown_chars_are_not_taken() {
        let (_d, mut s) = session_with("");
        assert!(!s.key(' ', 0));
        assert!(!s.key('আ', 0));
        assert!(!s.in_session());
    }

    #[test]
    fn every_mapped_char_types_without_panic() {
        let (_d, mut s) = session_with("");
        for c in '!'..='~' {
            assert!(s.key(c, 0), "{c:?}");
            s.commit(s.view().selected);
        }
    }

    #[test]
    fn out_of_range_indexes_are_safe() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "am");
        assert!(s.key('i', 999));
        let selected = s.view().candidates[s.view().selected].clone();
        assert_eq!(s.commit(999), selected);
        assert_eq!(s.commit(0), "", "nothing open: commit gives empty text");
    }

    #[test]
    fn commit_still_types_when_learning_cannot_save() {
        use std::os::unix::fs::PermissionsExt;
        let (_d, mut s) = session_with("");
        let data = s.paths.data_dir.clone();
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o555)).unwrap();
        if std::fs::write(data.join("probe"), "x").is_ok() {
            return; // running as root: permissions are not enforced
        }
        type_word(&mut s, "proshno");
        assert_eq!(s.commit(2), "পরশন");
        assert!(!s.in_session());
        assert!(s.status().engine_error.is_some());
        assert!(s.status().engine_error_at.is_some(), "errors carry a time, so a new one shows after dismissing");
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    use std::time::{Duration, SystemTime};

    /// Make a file look changed even if it was written within the same clock tick.
    fn touch_later(path: &std::path::Path) {
        let f = std::fs::File::options().write(true).open(path).unwrap();
        f.set_modified(SystemTime::now() + Duration::from_secs(5)).unwrap();
    }

    fn write_later(path: &std::path::Path, text: &str) {
        std::fs::write(path, text).unwrap();
        touch_later(path);
    }

    #[test]
    fn settings_change_applies_at_the_next_word() {
        let (_d, mut s) = session_with("");
        write_later(&s.paths.config_file.clone(), "[suggestions]\nemoji = true\n");
        type_word(&mut s, "proshno");
        assert!(s.settings().suggestions.emoji);
        assert!(s.view().candidates.iter().any(|c| is_emoji(c)));
    }

    #[test]
    fn settings_change_waits_for_next_word() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "prosh");
        write_later(&s.paths.config_file.clone(), "[suggestions]\nemoji = true\n");
        type_word(&mut s, "no");
        assert!(!s.view().candidates.iter().any(|c| is_emoji(c)), "changed mid-word");
        s.commit(0);
        type_word(&mut s, "proshno");
        assert!(s.view().candidates.iter().any(|c| is_emoji(c)));
    }

    #[test]
    fn broken_settings_keep_the_last_good_ones() {
        let (_d, mut s) = session_with("[suggestions]\nemoji = true\n");
        write_later(&s.paths.config_file.clone(), "[suggestions]\nemoji = \n");
        type_word(&mut s, "ami");
        assert!(s.settings().suggestions.emoji, "last good settings kept");
        let err = s.status().settings_error.clone().unwrap();
        assert!(err.contains("line 2"), "{err}");
        assert_eq!(Status::read(&s.paths.status_file()).settings_error, Some(err));
        s.commit(0);
        write_later(&s.paths.config_file.clone(), "[suggestions]\nemoji = false\n");
        type_word(&mut s, "ami");
        assert!(s.status().settings_error.is_none());
    }

    #[test]
    fn broken_settings_at_start_use_defaults() {
        let (_d, s) = session_with("emoji = = =");
        assert_eq!(s.settings(), &Settings::default());
        assert!(s.status().settings_error.is_some());
    }

    #[test]
    fn own_learning_write_does_not_rebuild() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        s.commit(2); // learns: riti writes the file
        let before = s.rebuilds;
        type_word(&mut s, "ami");
        assert_eq!(s.rebuilds, before);
    }

    #[test]
    fn outside_learned_edit_is_picked_up() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        s.commit(2);
        write_later(&s.paths.learned_file(), "{}");
        type_word(&mut s, "proshno");
        assert_eq!(s.rebuilds, 1);
        assert_eq!(s.view().selected, 0, "learned pick was removed outside");
    }

    #[test]
    fn deleted_learned_file_is_fine() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        s.commit(2);
        std::fs::remove_file(s.paths.learned_file()).unwrap();
        type_word(&mut s, "proshno");
        assert_eq!(s.view().selected, 0);
        assert_eq!(s.commit(0), "প\u{9cd}রশ\u{9cd}ন");
    }

    #[test]
    fn broken_autocorrect_written_later_is_moved_aside() {
        let (_d, mut s) = session_with("");
        write_later(&s.paths.autocorrect_file(), "not json");
        type_word(&mut s, "ami");
        assert_eq!(s.view().candidates[s.view().selected], "আমি");
        assert!(!s.paths.autocorrect_file().exists());
        assert_eq!(s.status().moved_files.len(), 1);
    }

    #[test]
    fn broken_learned_file_at_start_is_moved_aside() {
        let (d, _) = session_with("");
        let paths = Paths::under(d.path());
        std::fs::write(paths.learned_file(), "{").unwrap();
        let mut s = Session::new(paths);
        assert_eq!(s.status().moved_files.len(), 1);
        type_word(&mut s, "ami");
        assert_eq!(s.commit(0), "আমি");
    }
    #[test]
    fn deleted_data_dir_is_recreated_for_learning() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        s.commit(2);
        std::fs::remove_dir_all(&s.paths.data_dir).unwrap();
        type_word(&mut s, "proshno");
        assert_eq!(s.view().selected, 0, "learned pick went with the folder");
        assert_eq!(s.commit(2), "পরশন");
        let learned = std::fs::read_to_string(s.paths.learned_file()).unwrap();
        assert!(learned.contains("পরশন"), "{learned}");
    }
    #[test]
    fn typed_text_is_kept_when_the_list_is_off() {
        let (_d, mut s) = session_with("[suggestions]\nshow_list = false\n");
        type_word(&mut s, "amr");
        assert_eq!(s.view().aux, "amr");
        s.backspace(false);
        assert_eq!(s.view().aux, "am");
        s.backspace(true);
        assert!(!s.in_session());
        type_word(&mut s, "ami");
        assert_eq!(s.view().aux, "ami");
    }
    #[test]
    fn private_commit_types_but_does_not_learn() {
        let (_d, mut s) = session_with("");
        type_word(&mut s, "proshno");
        assert_eq!(s.commit_private(2), "পরশন");
        assert!(!s.in_session());
        assert!(!s.paths.learned_file().exists(), "nothing saved");
        type_word(&mut s, "proshno");
        assert_eq!(s.view().selected, 0, "nothing learned in memory either");
    }

    #[test]
    fn read_only_data_dir_notes_one_error_and_does_not_call_riti() {
        use std::os::unix::fs::PermissionsExt;
        let (_d, mut s) = session_with("");
        let data = s.paths.data_dir.clone();
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o555)).unwrap();
        s.sync_now_for_tests();
        for _ in 0..3 {
            type_word(&mut s, "proshno");
            assert_eq!(s.commit(2), "পরশন");
        }
        assert!(s.status().engine_error.is_some());
        assert_eq!(s.learn_failures, 0, "riti's learning was not even tried");
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}
