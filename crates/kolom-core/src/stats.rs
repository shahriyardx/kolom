//! How often and how recently each word was typed. Kolom's own file; riti
//! never reads it. Used to order suggestions and to sort learned words.
use crate::files::write_atomic;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub count: u32,
    /// Unix seconds.
    pub last: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub words: BTreeMap<String, Entry>,
}

impl Stats {
    /// Read the file. Missing: empty. Broken: moved to `<name>.broken-<secs>`, empty.
    pub fn read(path: &Path) -> Stats {
        let Ok(bytes) = std::fs::read(path) else { return Stats::default() };
        serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            let secs = crate::files::now_secs();
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let _ = std::fs::rename(path, path.with_file_name(format!("{name}.broken-{secs}")));
            Stats::default()
        })
    }

    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        write_atomic(path, &serde_json::to_vec(self)?)
    }

    pub fn record(&mut self, word: &str, now: u64) {
        let e = self.words.entry(word.to_owned()).or_default();
        e.count = e.count.saturating_add(1);
        e.last = now;
    }

    /// 0–1: how much this word has been picked. 63 picks give 1.
    pub fn picked(&self, word: &str) -> f32 {
        self.words.get(word).map_or(0.0, |e| ((1.0 + e.count as f32).log2() / 6.0).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_counts_and_dates() {
        let mut s = Stats::default();
        s.record("আমি", 10);
        s.record("আমি", 20);
        assert_eq!(s.words["আমি"], Entry { count: 2, last: 20 });
        assert!(s.picked("আমি") > 0.0 && s.picked("আমি") < 1.0);
        assert_eq!(s.picked("তুমি"), 0.0);
    }

    #[test]
    fn missing_file_is_empty_and_broken_file_is_moved_aside() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("stats.json");
        assert_eq!(Stats::read(&p), Stats::default());
        std::fs::write(&p, "{broken").unwrap();
        assert_eq!(Stats::read(&p), Stats::default());
        assert!(!p.exists());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1, "moved, not deleted");
    }

    #[test]
    fn write_then_read() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("stats.json");
        let mut s = Stats::default();
        s.record("আমি", 5);
        s.write(&p).unwrap();
        assert_eq!(Stats::read(&p), s);
    }
}
