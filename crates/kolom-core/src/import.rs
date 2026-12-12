use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::emoji::is_emoji;
use crate::files::write_atomic;
use std::io;

/// What an import copied.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportReport {
    pub autocorrect: usize,
    pub learned: usize,
    pub skipped_emoji: usize,
}

/// OpenBangla Keyboard's user data folder, if the home folder is known.
pub fn openbangla_dir() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("openbangla-keyboard"))
}

/// Copy OpenBangla's autocorrect entries and learned words into Kolom's data
/// dir. Entries Kolom already has win. Learned emoji picks are dropped.
/// Missing or broken OpenBangla files count as empty.
pub fn import_openbangla(from: &Path, to: &Path) -> io::Result<ImportReport> {
    let mut report = ImportReport::default();
    for name in ["autocorrect.json", "phonetic-candidate-selection.json"] {
        let theirs = read_map(&from.join(name));
        if theirs.is_empty() {
            continue;
        }
        let target = to.join(name);
        let mut ours = read_map(&target);
        let mut added = 0;
        for (typed, word) in theirs {
            if name != "autocorrect.json" && is_emoji(&word) {
                report.skipped_emoji += 1;
                continue;
            }
            if !ours.contains_key(&typed) {
                ours.insert(typed, word);
                added += 1;
            }
        }
        write_atomic(&target, &serde_json::to_vec_pretty(&ours)?)?;
        if name == "autocorrect.json" {
            report.autocorrect = added;
        } else {
            report.learned = added;
        }
    }
    Ok(report)
}

fn read_map(path: &Path) -> BTreeMap<String, String> {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const LEARNED: &str = "phonetic-candidate-selection.json";

    fn read(p: &Path) -> BTreeMap<String, String> {
        serde_json::from_slice(&fs::read(p).unwrap()).unwrap()
    }

    #[test]
    fn copies_both_files_and_drops_emoji_picks() {
        let from = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        fs::write(from.path().join("autocorrect.json"), r#"{"ami":"ami","tumi":"tumi"}"#).unwrap();
        fs::write(from.path().join(LEARNED), r#"{"proshno":"⁉️","bhalo":"ভালো"}"#).unwrap();

        let r = import_openbangla(from.path(), to.path()).unwrap();
        assert_eq!(r, ImportReport { autocorrect: 2, learned: 1, skipped_emoji: 1 });
        assert_eq!(read(&to.path().join("autocorrect.json")).len(), 2);
        let learned = read(&to.path().join(LEARNED));
        assert_eq!(learned.get("bhalo").map(String::as_str), Some("ভালো"));
        assert!(!learned.contains_key("proshno"));
    }

    #[test]
    fn kolom_entries_win() {
        let from = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        fs::write(from.path().join(LEARNED), r#"{"bhalo":"ভাল","ami":"আমি"}"#).unwrap();
        fs::write(to.path().join(LEARNED), r#"{"bhalo":"ভালো"}"#).unwrap();

        let r = import_openbangla(from.path(), to.path()).unwrap();
        assert_eq!(r.learned, 1);
        let learned = read(&to.path().join(LEARNED));
        assert_eq!(learned["bhalo"], "ভালো");
        assert_eq!(learned["ami"], "আমি");
    }

    #[test]
    fn missing_or_broken_openbangla_files_import_nothing() {
        let from = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        fs::write(from.path().join("autocorrect.json"), "broken").unwrap();
        let r = import_openbangla(from.path(), to.path()).unwrap();
        assert_eq!(r, ImportReport::default());
        assert!(!to.path().join("autocorrect.json").exists());
    }
}
