use serde::{Deserialize, Serialize};
use std::path::Path;

use riti::config::Config;
use std::io::ErrorKind;

/// Everything in `config.toml`. Missing keys take their defaults; unknown keys are ignored.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub suggestions: Suggestions,
    pub typing: Typing,
    pub list: List,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Suggestions {
    /// Emoji in the suggestion list.
    pub emoji: bool,
    /// The typed English word as a candidate.
    pub include_english: bool,
    /// false: type the top suggestion directly, no list.
    pub show_list: bool,
    /// After a space, show words that often come next.
    pub next_word: bool,
    /// Also match near spellings (o/a, i/ee, u/oo, double letters).
    pub near_spellings: bool,
    /// An English word also gives its Bangla spelling and meaning: love → লাভ, ভালোবাসা.
    pub english: bool,
}

impl Default for Suggestions {
    fn default() -> Self {
        Suggestions { emoji: false, include_english: true, show_list: true, next_word: true, near_spellings: true, english: true }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Typing {
    /// " and ' become curly quotes.
    pub smart_quotes: bool,
    /// 123 instead of ১২৩.
    pub english_digits: bool,
    /// "." types । (false: types ".").
    pub dari: bool,
    /// "$" types ৳ (false: types "$").
    pub taka: bool,
    /// Learn picks and count typed words.
    pub learn: bool,
}

impl Default for Typing {
    fn default() -> Self {
        Typing { smart_quotes: true, english_digits: false, dari: true, taka: true, learn: true }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct List {
    /// List across (true) or down (false).
    pub horizontal: bool,
    /// Enter types the selected word (true) or the typed English text (false).
    pub enter_commits: bool,
    /// How many suggestions to show; see `size()`.
    pub size: u8,
    /// 1–9 pick from the open list.
    pub number_keys: bool,
    /// Show the typed English letters above the list.
    pub show_typed: bool,
}

impl List {
    /// The list size, kept between 3 and 9.
    pub fn size(&self) -> usize {
        self.size.clamp(3, 9) as usize
    }
}

impl Default for List {
    fn default() -> Self {
        List { horizontal: true, enter_commits: true, size: 9, number_keys: false, show_typed: true }
    }
}

/// Read the settings file. A missing file gives the defaults.
/// A file that cannot be read or parsed gives an error message for people.
pub fn load(path: &Path) -> Result<Settings, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|e| e.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

impl Settings {
    /// riti's config for these settings. Creates `data_dir` if it is missing
    /// (for example after the user deleted it).
    pub fn riti_config(&self, data_dir: &Path) -> Config {
        let mut c = Config::default();
        c.set_layout_file_path("avro_phonetic");
        let _ = std::fs::create_dir_all(data_dir);
        if !c.set_user_dir(&data_dir.to_string_lossy()) {
            // riti would keep its default user dir, OpenBangla's, and overwrite
            // that user's learned words. Point it at a folder where no file can
            // be created instead: learning then fails, and Session::commit
            // catches that and keeps typing. "/" exists on Linux and macOS
            // (macOS has no /proc).
            c.set_user_dir("/");
        }
        c.set_phonetic_suggestion(self.suggestions.show_list);
        c.set_suggestion_include_english(self.suggestions.include_english);
        c.set_smart_quote(self.typing.smart_quotes);
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &tempfile::TempDir, text: &str) -> std::path::PathBuf {
        let p = dir.path().join("config.toml");
        std::fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn new_switch_defaults() {
        let s = Settings::default();
        assert!(!s.typing.english_digits && s.typing.dari && s.typing.taka && s.typing.learn);
        assert!(s.suggestions.next_word && s.suggestions.near_spellings);
        assert!(s.suggestions.english);
        assert_eq!(s.list.size, 9);
        assert!(!s.list.number_keys && s.list.show_typed);
    }

    #[test]
    fn list_size_is_kept_between_3_and_9() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(&write(&dir, "[list]\nsize = 1\n")).unwrap().list.size(), 3);
        assert_eq!(load(&write(&dir, "[list]\nsize = 40\n")).unwrap().list.size(), 9);
        assert_eq!(load(&write(&dir, "[list]\nsize = 5\n")).unwrap().list.size(), 5);
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let s = load(&dir.path().join("nope.toml")).unwrap();
        assert_eq!(s, Settings::default());
        assert!(!s.suggestions.emoji);
        assert!(s.suggestions.include_english);
        assert!(s.suggestions.show_list);
        assert!(s.typing.smart_quotes);
        assert!(s.list.horizontal);
        assert!(s.list.enter_commits);
    }

    #[test]
    fn missing_keys_take_defaults_and_unknown_keys_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let p = write(&dir, "[suggestions]\nemoji = true\nfuture_thing = 3\n[other]\nx = 1\n");
        let s = load(&p).unwrap();
        assert!(s.suggestions.emoji);
        assert!(s.suggestions.show_list);
        assert!(s.typing.smart_quotes);
    }

    #[test]
    fn broken_file_is_an_error_with_a_line_number() {
        let dir = tempfile::tempdir().unwrap();
        let p = write(&dir, "[suggestions]\nemoji = \n");
        let err = load(&p).unwrap_err();
        assert!(err.contains("line 2"), "{err}");
    }

    #[test]
    fn riti_config_uses_the_data_dir_and_switches() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Settings::default();
        s.suggestions.show_list = false;
        s.suggestions.include_english = false;
        s.typing.smart_quotes = false;
        let c = s.riti_config(dir.path());
        assert!(c.is_phonetic());
        assert_eq!(c.get_user_phonetic_selection_data(), dir.path().join("phonetic-candidate-selection.json"));
        assert!(!c.get_phonetic_suggestion());
        assert!(!c.get_suggestion_include_english());
        assert!(!c.get_smart_quote());
    }
    #[test]
    fn riti_config_creates_a_missing_data_dir() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("gone/data");
        let c = Settings::default().riti_config(&data);
        assert!(data.is_dir());
        assert_eq!(c.get_user_phonetic_selection_data(), data.join("phonetic-candidate-selection.json"));
    }

    #[test]
    fn riti_config_never_falls_back_to_openbangla() {
        // A data dir that cannot be created (its parent is a file).
        let c = Settings::default().riti_config(std::path::Path::new("/dev/null/kolom"));
        let learned = c.get_user_phonetic_selection_data();
        assert!(!learned.to_string_lossy().contains("openbangla"), "{}", learned.display());
    }
}
