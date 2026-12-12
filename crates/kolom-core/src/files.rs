use std::path::{Path, PathBuf};

use std::collections::HashMap;
use std::fs;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

/// Write a file so a reader never sees half of it: write a temp file in the
/// same folder, then rename it over the old one.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // A symlinked file (dotfiles) stays a link: write to what it points at.
    let target;
    let path = if fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        target.as_path()
    } else {
        path
    };
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = dir.join(format!(".{name}.tmp"));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Modified time and size of a file, or None if it does not exist.
/// Used to spot changes made by someone else.
pub type Stamp = Option<(SystemTime, u64)>;

pub fn stamp(path: &Path) -> Stamp {
    let m = fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// riti panics on a user file that is not a JSON object of strings.
/// If `path` is such a file, move it to `<name>.broken-<unix seconds>` and
/// return the new path. Missing and good files are left alone.
pub fn quarantine_if_broken(path: &Path) -> Option<PathBuf> {
    let bytes = fs::read(path).ok()?;
    if serde_json::from_slice::<HashMap<String, String>>(&bytes).is_ok() {
        return None;
    }
    let secs = now_secs();
    let name = path.file_name()?.to_string_lossy().into_owned();
    let to = path.with_file_name(format!("{name}.broken-{secs}"));
    fs::rename(path, &to).ok()?;
    Some(to)
}

use std::collections::BTreeMap;

/// A riti user file as a sorted map. Missing or broken files read as empty.
pub fn read_map(path: &Path) -> BTreeMap<String, String> {
    fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Save a riti user file atomically.
pub fn write_map(path: &Path, map: &BTreeMap<String, String>) -> io::Result<()> {
    write_atomic(path, &serde_json::to_vec_pretty(map)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn write_atomic_creates_folders_and_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a/b/file.json");
        write_atomic(&p, b"one").unwrap();
        write_atomic(&p, b"two").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"two");
        // no temp file left behind
        assert_eq!(fs::read_dir(p.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn stamp_is_none_for_missing_and_changes_with_content() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        assert_eq!(stamp(&p), None);
        fs::write(&p, "1").unwrap();
        let a = stamp(&p);
        assert!(a.is_some());
        fs::write(&p, "22").unwrap();
        assert_ne!(stamp(&p), a);
    }

    #[test]
    fn good_and_missing_files_are_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("autocorrect.json");
        assert_eq!(quarantine_if_broken(&p), None);
        fs::write(&p, r#"{"ami":"আমি"}"#).unwrap();
        assert_eq!(quarantine_if_broken(&p), None);
        assert!(p.exists());
    }

    #[test]
    fn broken_and_empty_files_are_moved_aside() {
        for text in ["not json", "", r#"{"a": 1}"#, "[]"] {
            let dir = tempfile::tempdir().unwrap();
            let p = dir.path().join("autocorrect.json");
            fs::write(&p, text).unwrap();
            let moved = quarantine_if_broken(&p).expect(text);
            assert!(!p.exists());
            assert!(moved.file_name().unwrap().to_string_lossy().starts_with("autocorrect.json.broken-"));
            assert_eq!(fs::read_to_string(&moved).unwrap(), text);
        }
    }

    #[cfg(unix)]
    #[test]
    fn writing_through_a_symlink_keeps_the_link() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.toml");
        let link = dir.path().join("config.toml");
        fs::write(&real, "old").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write_atomic(&link, b"new").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "new");
    }
}
