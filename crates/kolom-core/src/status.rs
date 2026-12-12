use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::files::write_atomic;

/// Problems the settings app shows in its banner. Written by the core.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Status {
    /// Why config.toml is not in use (includes the line number), or None.
    pub settings_error: Option<String>,
    /// Broken data files the core moved aside (their new paths).
    pub moved_files: Vec<String>,
    /// The last engine problem (a caught crash, a failed save), or None.
    pub engine_error: Option<String>,
    /// When `engine_error` happened (unix seconds), so the settings app can
    /// tell a new problem from one the user already dismissed.
    pub engine_error_at: Option<u64>,
}

impl Status {
    /// A missing or broken status file reads as "no problems".
    pub fn read(path: &Path) -> Status {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Best effort: a status file that cannot be written must never stop typing.
    pub fn write(&self, path: &Path) {
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = write_atomic(path, &bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_broken_status_reads_as_default() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("status.json");
        assert_eq!(Status::read(&p), Status::default());
        std::fs::write(&p, "nope").unwrap();
        assert_eq!(Status::read(&p), Status::default());
    }

    #[test]
    fn write_then_read() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("state/status.json");
        let s = Status {
            settings_error: Some("line 2".into()),
            moved_files: vec!["/x.broken-1".into()],
            engine_error: None,
            engine_error_at: None,
        };
        s.write(&p);
        assert_eq!(Status::read(&p), s);
    }
}
