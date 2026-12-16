use std::path::{Path, PathBuf};

/// Where Kolom keeps its files.
#[derive(Clone, Debug)]
pub struct Paths {
    /// `~/.config/kolom/config.toml`
    pub config_file: PathBuf,
    /// `~/.local/share/kolom`: riti's user dir (autocorrect, learned words).
    pub data_dir: PathBuf,
    /// `~/.local/state/kolom`: status for the settings app.
    pub state_dir: PathBuf,
}

impl Paths {
    /// The normal XDG places.
    pub fn from_xdg() -> Paths {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        if cfg!(target_os = "macos") {
            // ~/Library/Application Support/kolom: config.toml, data/, state/.
            let support = dirs::data_dir().unwrap_or_else(|| home.join("Library/Application Support"));
            return Paths::under(&support.join("kolom"));
        }
        let config = dirs::config_dir().unwrap_or_else(|| home.join(".config"));
        let data = dirs::data_dir().unwrap_or_else(|| home.join(".local/share"));
        let state = dirs::state_dir().unwrap_or_else(|| home.join(".local/state"));
        Paths {
            config_file: config.join("kolom/config.toml"),
            data_dir: data.join("kolom"),
            state_dir: state.join("kolom"),
        }
    }

    /// Everything under one folder. For tests and the settings app's Try it box.
    pub fn under(root: &Path) -> Paths {
        Paths {
            config_file: root.join("config.toml"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
        }
    }

    /// Kolom's own counts of typed words.
    pub fn stats_file(&self) -> PathBuf {
        self.data_dir.join("stats.json")
    }

    pub fn learned_file(&self) -> PathBuf {
        self.data_dir.join("phonetic-candidate-selection.json")
    }

    pub fn autocorrect_file(&self) -> PathBuf {
        self.data_dir.join("autocorrect.json")
    }

    pub fn status_file(&self) -> PathBuf {
        self.state_dir.join("status.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_keeps_everything_in_application_support() {
        let p = Paths::from_xdg();
        assert!(p.config_file.ends_with("Library/Application Support/kolom/config.toml"), "{:?}", p.config_file);
        assert!(p.data_dir.ends_with("Library/Application Support/kolom/data"), "{:?}", p.data_dir);
        assert!(p.state_dir.ends_with("Library/Application Support/kolom/state"), "{:?}", p.state_dir);
    }

    #[test]
    fn under_puts_everything_in_one_folder() {
        let p = Paths::under(Path::new("/r"));
        assert_eq!(p.config_file, PathBuf::from("/r/config.toml"));
        assert_eq!(p.learned_file(), PathBuf::from("/r/data/phonetic-candidate-selection.json"));
        assert_eq!(p.autocorrect_file(), PathBuf::from("/r/data/autocorrect.json"));
        assert_eq!(p.status_file(), PathBuf::from("/r/state/status.json"));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn xdg_paths_end_in_kolom() {
        let p = Paths::from_xdg();
        assert!(p.config_file.ends_with("kolom/config.toml"));
        assert!(p.data_dir.ends_with("kolom"));
        assert!(p.state_dir.ends_with("kolom"));
    }
}
