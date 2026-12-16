//! Everything the settings app does, as plain Rust. The QML bridge only calls these.
use kolom_core::files::write_atomic;
use kolom_core::{settings, Paths, Settings, Status};
use std::path::{Path, PathBuf};

use std::fs;
use std::io::ErrorKind;
use std::time::{SystemTime, UNIX_EPOCH};

/// Every switch the app shows, as (section, key) in config.toml.
pub const KEYS: [(&str, &str); 15] = [
    ("suggestions", "emoji"),
    ("suggestions", "include_english"),
    ("suggestions", "english"),
    ("suggestions", "show_list"),
    ("suggestions", "next_word"),
    ("suggestions", "near_spellings"),
    ("typing", "smart_quotes"),
    ("typing", "english_digits"),
    ("typing", "dari"),
    ("typing", "taka"),
    ("typing", "learn"),
    ("list", "horizontal"),
    ("list", "enter_commits"),
    ("list", "number_keys"),
    ("list", "show_typed"),
];

/// The normal XDG paths, or all files under `$KOLOM_ROOT` (tests, screenshots).
pub fn paths() -> Paths {
    match std::env::var_os("KOLOM_ROOT") {
        Some(root) => Paths::under(Path::new(&root)),
        None => Paths::from_xdg(),
    }
}

fn now_nanos() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

/// Turn one setting on or off in config.toml, keeping comments and other keys.
/// Refuses unknown keys and a file that does not parse (it would be lost).
pub fn set_setting(paths: &Paths, key: &str, on: bool) -> Result<(), String> {
    key.split_once('.').filter(|k| KEYS.contains(k)).ok_or_else(|| format!("Unknown setting: {key}"))?;
    edit_config(paths, key, toml_edit::value(on))
}

/// Set a number in config.toml. Only `list.size` (3–9) is a number.
pub fn set_number(paths: &Paths, key: &str, value: i64) -> Result<(), String> {
    if key != "list.size" {
        return Err(format!("Unknown setting: {key}"));
    }
    if !(3..=9).contains(&value) {
        return Err("The list shows 3 to 9 words.".into());
    }
    edit_config(paths, key, toml_edit::value(value))
}

/// Write one value into config.toml, keeping comments and other keys.
/// Refuses a file that does not parse (it would be lost).
fn edit_config(paths: &Paths, key: &str, value: toml_edit::Item) -> Result<(), String> {
    let (section, name) = key.split_once('.').ok_or_else(|| format!("Unknown setting: {key}"))?;
    let text = match fs::read_to_string(&paths.config_file) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| e.to_string())?;
    let root = doc.as_table_mut();
    if !root.contains_key(section) {
        root.insert(section, toml_edit::table());
    }
    let table = root
        .get_mut(section)
        .and_then(|item| item.as_table_like_mut())
        .ok_or_else(|| format!("“{section}” in config.toml is not a section"))?;
    table.insert(name, value);
    write_atomic(&paths.config_file, doc.to_string().as_bytes()).map_err(|e| e.to_string())
}

/// Move config.toml aside as config.toml.old-<seconds>; Kolom then uses the defaults.
pub fn reset_settings(paths: &Paths) {
    // Nanoseconds: two resets in one second must not overwrite the first backup.
    let old = paths.config_file.with_file_name(format!("config.toml.old-{}", now_nanos()));
    let _ = fs::rename(&paths.config_file, old);
}

/// Problems the user already dismissed, so the banner stays away. The engine
/// owns status.json; the app never writes it.
fn dismissed_file(paths: &Paths) -> PathBuf {
    paths.state_dir.join("dismissed.json")
}

fn dismissed(paths: &Paths) -> Vec<String> {
    fs::read(dismissed_file(paths))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// An engine error is dismissed together with its time, so the same message
/// raised again later shows again.
fn engine_error_key(status: &Status) -> Option<String> {
    let at = status.engine_error_at.unwrap_or(0);
    status.engine_error.as_ref().map(|e| format!("{e}@{at}"))
}

/// Hide the current moved-file and engine problems.
pub fn dismiss_problems(paths: &Paths) {
    let status = Status::read(&paths.status_file());
    let mut list = dismissed(paths);
    list.extend(engine_error_key(&status));
    list.extend(status.moved_files);
    if let Ok(bytes) = serde_json::to_vec(&list) {
        let _ = write_atomic(&dismissed_file(paths), &bytes);
    }
}

/// Everything QML shows, as one JSON object.
/// The settings app's own preferences, in ~/.config/kolom/app.toml.
/// The engine never reads this file.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AppPrefs {
    /// "system", "light" or "dark".
    pub theme: String,
    pub check_updates: bool,
    /// Unix seconds of the last update check.
    pub last_check: u64,
    /// The newest version seen, like "0.2.0" ("" = none).
    pub latest: String,
    /// The first-run welcome was dismissed.
    pub welcomed: bool,
}

impl Default for AppPrefs {
    fn default() -> Self {
        AppPrefs { theme: "system".into(), check_updates: true, last_check: 0, latest: String::new(), welcomed: false }
    }
}

pub fn app_file(paths: &Paths) -> PathBuf {
    paths.config_file.with_file_name("app.toml")
}

/// Missing or broken: the defaults (a broken file is left alone until a change).
pub fn read_prefs(paths: &Paths) -> AppPrefs {
    fs::read_to_string(app_file(paths)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
}

pub fn set_pref(paths: &Paths, key: &str, value: &str) -> Result<(), String> {
    let mut p = read_prefs(paths);
    let flag = || value.parse::<bool>().map_err(|_| format!("{key} is true or false"));
    match key {
        "theme" if ["system", "light", "dark"].contains(&value) => p.theme = value.into(),
        "check_updates" => p.check_updates = flag()?,
        "welcomed" => p.welcomed = flag()?,
        "last_check" => p.last_check = value.parse().map_err(|_| "last_check is a number".to_string())?,
        "latest" => p.latest = value.into(),
        _ => return Err(format!("Unknown preference: {key}={value}")),
    }
    let text = toml::to_string(&p).map_err(|e| e.to_string())?;
    write_atomic(&app_file(paths), text.as_bytes()).map_err(|e| e.to_string())
}

pub const REPO: &str = "shahriyardx/kolom";

fn version(s: &str) -> Option<Vec<u64>> {
    s.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect()
}

pub fn is_newer(current: &str, tag: &str) -> bool {
    matches!((version(current), version(tag)), (Some(c), Some(t)) if t > c)
}

/// True when app.toml exists but does not parse: it may say updates are
/// off, and only a change the user makes may replace it.
fn prefs_broken(paths: &Paths) -> bool {
    fs::read_to_string(app_file(paths)).is_ok_and(|t| toml::from_str::<AppPrefs>(&t).is_err())
}

/// Is an update check due, by the prefs file? Never with a broken file.
pub fn update_due_for(paths: &Paths, now: u64) -> bool {
    !prefs_broken(paths) && update_due(&read_prefs(paths), now)
}

pub fn update_due(p: &AppPrefs, now: u64) -> bool {
    p.check_updates && now.saturating_sub(p.last_check) >= 86_400
}

pub fn update_command(os_release: &str) -> String {
    if os_release.is_empty() {
        // macOS (no /etc/os-release): the install line updates Kolom.
        return format!("Update with: curl -fsSL https://raw.githubusercontent.com/{REPO}/main/install.sh | sh");
    }
    let ids: Vec<&str> = os_release
        .lines()
        .filter_map(|l| l.strip_prefix("ID=").or_else(|| l.strip_prefix("ID_LIKE=")))
        .flat_map(|v| v.trim_matches('"').split(' '))
        .collect();
    if ids.contains(&"arch") {
        "Update with: yay -Syu kolom".into()
    } else {
        format!("Download the new packages from https://github.com/{REPO}/releases")
    }
}

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
}

pub fn update_result(paths: &Paths, body: &str, now: u64) {
    if prefs_broken(paths) {
        return;
    }
    let _ = set_pref(paths, "last_check", &now.to_string());
    if let Ok(r) = serde_json::from_str::<Release>(body) {
        if version(&r.tag_name).is_some() {
            let _ = set_pref(paths, "latest", r.tag_name.trim_start_matches('v'));
        }
    }
}

pub fn state_json(paths: &Paths, openbangla: Option<&Path>, ime: &str) -> String {
    let (settings, settings_error) = match settings::load(&paths.config_file) {
        Ok(s) => (s, String::new()),
        Err(e) => (Settings::default(), e),
    };
    let status = Status::read(&paths.status_file());
    let hidden = dismissed(paths);
    let moved: Vec<String> = status.moved_files.iter().filter(|m| !hidden.contains(m)).cloned().collect();
    let engine_error = match engine_error_key(&status) {
        Some(key) if !hidden.contains(&key) => status.engine_error.clone().unwrap_or_default(),
        _ => String::new(),
    };
    let prefs = read_prefs(paths);
    serde_json::json!({
        "settings": settings,
        "settings_error": settings_error,
        "moved": moved,
        "engine_error": engine_error,
        "ime": ime,
        "import_offer": import_offer(paths, openbangla),
        "version": env!("CARGO_PKG_VERSION"),
        "update": {
            // Tests and screenshots (KOLOM_ROOT) never reach the network,
            // unless KOLOM_UPDATE_FORCE asks for it.
            "due": update_due_for(paths, kolom_core::files::now_secs())
                && (std::env::var_os("KOLOM_ROOT").is_none() || std::env::var_os("KOLOM_UPDATE_FORCE").is_some()),
            "url": std::env::var("KOLOM_UPDATE_URL").unwrap_or_else(|_| format!("https://api.github.com/repos/{REPO}/releases/latest")),
            "latest": prefs.latest,
            "newer": is_newer(env!("CARGO_PKG_VERSION"), &prefs.latest),
            "command": update_command(&fs::read_to_string("/etc/os-release").unwrap_or_default()),
            "page": format!("https://github.com/{REPO}/releases/latest"),
        },
        "app": prefs,
    })
    .to_string()
}

use kolom_core::Session;

/// What the Try it box shows.
#[derive(Debug, Default, serde::Serialize)]
pub struct Preview {
    /// The whole input in Bangla; the last, unfinished word uses its selected candidate.
    pub text: String,
    /// Candidates for the unfinished word (empty after a space).
    pub candidates: Vec<String>,
    pub selected: usize,
}

/// Type `input` into a fresh session with the user's settings and files.
/// Words end without learning, so the Try it box never changes learned words.
pub fn preview(paths: &Paths, input: &str) -> Preview {
    // Work on a copy of the word files, so the Try it box never moves, rewrites
    // or reports on the user's real files (spec §4.4).
    let scratch = Paths {
        config_file: paths.config_file.clone(),
        data_dir: paths.state_dir.join("preview/data"),
        state_dir: paths.state_dir.join("preview/state"),
    };
    let _ = fs::create_dir_all(&scratch.data_dir);
    for (from, to) in [
        (paths.autocorrect_file(), scratch.autocorrect_file()),
        (paths.learned_file(), scratch.learned_file()),
    ] {
        if fs::copy(&from, &to).is_err() {
            let _ = fs::remove_file(&to);
        }
    }
    let mut s = Session::new(scratch);
    let mut text = String::new();
    // Type like the keyboard, in a private field: `\` words work, nothing
    // is learned and no next-word list opens.
    let private = kolom_core::Mods { private: true, ..Default::default() };
    for c in input.chars() {
        let kind = match c {
            ' ' => kolom_core::KeyKind::Space,
            '\n' => kolom_core::KeyKind::Enter,
            c => kolom_core::KeyKind::Char(c),
        };
        let out = s.handle(kind, private);
        text.push_str(&out.commit);
        // Enter types an open word and is used: the line break still belongs in the text.
        if !out.used || c == '\n' {
            text.push(c);
        }
    }
    if !s.busy() {
        return Preview { text, ..Preview::default() };
    }
    let view = s.view().clone();
    text.push_str(view.candidates.get(view.selected).map(String::as_str).unwrap_or(""));
    Preview { text, candidates: view.candidates, selected: view.selected }
}

/// `input` in Bangla, as Kolom would type it (used to show autocorrect results).
pub fn convert(paths: &Paths, input: &str) -> String {
    preview(paths, input).text
}

use kolom_core::files::{read_map, write_map};
use kolom_core::import::import_openbangla;

/// The file behind a word list: "autocorrect" or "learned".
pub fn word_file(paths: &Paths, kind: &str) -> Option<PathBuf> {
    match kind {
        "autocorrect" => Some(paths.autocorrect_file()),
        "learned" => Some(paths.learned_file()),
        _ => None,
    }
}

/// `[[typed, value], ...]`, sorted by what is typed.
pub fn words_json(paths: &Paths, kind: &str) -> String {
    let map = word_file(paths, kind).map(|f| read_map(&f)).unwrap_or_default();
    let stats = kolom_core::Stats::read(&paths.stats_file());
    let rows: Vec<(String, String, u32, u64)> = map
        .into_iter()
        .map(|(typed, value)| {
            let (count, last) = stats.words.get(&value).map_or((0, 0), |e| (e.count, e.last));
            (typed, value, count, last)
        })
        .collect();
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
}

fn edit_words(paths: &Paths, kind: &str, f: impl FnOnce(&mut std::collections::BTreeMap<String, String>)) {
    if let Some(file) = word_file(paths, kind) {
        // A broken file would read as empty and be overwritten: keep it aside first.
        kolom_core::files::quarantine_if_broken(&file);
        let mut map = read_map(&file);
        f(&mut map);
        let _ = write_map(&file, &map);
    }
}

/// Change an entry's key and value in one write. `overwrite`: replace an
/// entry that already uses `new`; without it, Err("exists").
pub fn rename_word(paths: &Paths, kind: &str, old: &str, new: &str, value: &str, overwrite: bool) -> Result<(), String> {
    let file = word_file(paths, kind).ok_or("Unknown list")?;
    if old != new && !overwrite && read_map(&file).contains_key(new) {
        return Err("exists".into());
    }
    edit_words(paths, kind, |m| {
        m.remove(old);
        m.insert(new.to_owned(), value.to_owned());
    });
    Ok(())
}

pub fn set_word(paths: &Paths, kind: &str, typed: &str, value: &str) {
    edit_words(paths, kind, |m| {
        m.insert(typed.to_owned(), value.to_owned());
    });
}

pub fn remove_word(paths: &Paths, kind: &str, typed: &str) {
    edit_words(paths, kind, |m| {
        m.remove(typed);
    });
}

pub fn clear_words(paths: &Paths, kind: &str) {
    edit_words(paths, kind, |m| m.clear());
}

fn import_marker(paths: &Paths) -> PathBuf {
    paths.state_dir.join("openbangla-import-done")
}

/// True when OpenBangla data exists and the user has not imported or skipped it.
pub fn import_offer(paths: &Paths, openbangla: Option<&Path>) -> bool {
    let Some(dir) = openbangla else { return false };
    !import_marker(paths).exists()
        && (dir.join("autocorrect.json").exists() || dir.join("phonetic-candidate-selection.json").exists())
}

/// Copy OpenBangla's words in and say what happened.
pub fn import_now(paths: &Paths, openbangla: &Path) -> String {
    match import_openbangla(openbangla, &paths.data_dir) {
        Ok(r) => {
            skip_import(paths);
            let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
            let entries = if r.autocorrect == 1 {
                "1 autocorrect entry".to_string()
            } else {
                format!("{} autocorrect entries", r.autocorrect)
            };
            let mut msg = format!("Copied {} and {entries} from OpenBangla.", plural(r.learned, "learned word"));
            if r.skipped_emoji > 0 {
                msg.push_str(&format!(" Left out {}.", plural(r.skipped_emoji, "emoji pick")));
            }
            msg
        }
        Err(e) => format!("Could not copy from OpenBangla: {e}"),
    }
}

/// Do not offer the import again.
pub fn skip_import(paths: &Paths) {
    let _ = write_atomic(&import_marker(paths), b"");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn root() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths::under(d.path());
        (d, p)
    }

    #[test]
    fn set_setting_creates_the_file_and_the_engine_reads_it() {
        let (_d, p) = root();
        set_setting(&p, "suggestions.emoji", true).unwrap();
        set_setting(&p, "list.horizontal", false).unwrap();
        let s = settings::load(&p.config_file).unwrap();
        assert!(s.suggestions.emoji);
        assert!(!s.list.horizontal);
        assert!(s.suggestions.show_list);
    }

    #[test]
    fn set_setting_keeps_comments_and_other_keys() {
        let (_d, p) = root();
        fs::write(&p.config_file, "# my note\n[suggestions]\nemoji = false # keep\nfuture = 1\n").unwrap();
        set_setting(&p, "suggestions.emoji", true).unwrap();
        let text = fs::read_to_string(&p.config_file).unwrap();
        assert!(text.contains("# my note"), "{text}");
        assert!(text.contains("future = 1"), "{text}");
        assert!(settings::load(&p.config_file).unwrap().suggestions.emoji);
    }

    #[test]
    fn set_setting_refuses_unknown_keys() {
        let (_d, p) = root();
        assert!(set_setting(&p, "suggestions.nope", true).is_err());
        assert!(set_setting(&p, "emoji", true).is_err());
        assert!(!p.config_file.exists());
    }

    #[test]
    fn set_setting_refuses_a_broken_file() {
        let (_d, p) = root();
        fs::write(&p.config_file, "[suggestions\nemoji = ").unwrap();
        assert!(set_setting(&p, "suggestions.emoji", true).is_err());
        assert_eq!(fs::read_to_string(&p.config_file).unwrap(), "[suggestions\nemoji = ");
    }

    #[test]
    fn reset_moves_the_file_aside() {
        let (_d, p) = root();
        fs::write(&p.config_file, "broken = = =").unwrap();
        reset_settings(&p);
        assert!(!p.config_file.exists());
        let kept = fs::read_dir(p.config_file.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().starts_with("config.toml.old-"));
        assert!(kept);
    }

    #[test]
    fn state_shows_settings_and_errors() {
        let (_d, p) = root();
        fs::write(&p.config_file, "[suggestions]\nemoji = true\n").unwrap();
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["settings"]["suggestions"]["emoji"], true);
        assert_eq!(v["settings_error"], "");
        assert_eq!(v["import_offer"], false);

        fs::write(&p.config_file, "[suggestions]\nemoji = \n").unwrap();
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert!(v["settings_error"].as_str().unwrap().contains("line 2"));
    }

    #[test]
    fn dismissed_problems_stay_hidden() {
        let (_d, p) = root();
        Status {
            settings_error: None,
            moved_files: vec!["/x/autocorrect.json.broken-1".into()],
            engine_error: Some("Could not save learned words.".into()),
            engine_error_at: Some(1),
        }
        .write(&p.status_file());
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["moved"].as_array().unwrap().len(), 1);
        assert_eq!(v["engine_error"], "Could not save learned words.");
        dismiss_problems(&p);
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["moved"].as_array().unwrap().len(), 0);
        assert_eq!(v["engine_error"], "");
    }

    #[test]
    fn preview_converts_words_and_lists_the_last_one() {
        let (_d, p) = root();
        let r = preview(&p, "ami tu");
        assert!(r.text.starts_with("আমি "), "{}", r.text);
        assert!(!r.candidates.is_empty());
        assert_eq!(r.text, format!("আমি {}", r.candidates[r.selected]));
        let done = preview(&p, "ami tumi ");
        assert_eq!(done.text, "আমি তুমি ");
        assert!(done.candidates.is_empty());
    }

    #[test]
    fn preview_uses_the_settings() {
        let (_d, p) = root();
        assert!(!preview(&p, "manush").candidates.iter().any(|c| c.contains('👨')));
        set_setting(&p, "suggestions.emoji", true).unwrap();
        assert!(preview(&p, "manush").candidates.iter().any(|c| c.contains('👨')));
    }

    #[test]
    fn preview_keeps_unknown_characters() {
        let (_d, p) = root();
        let r = preview(&p, "আমি  😀\tami");
        assert!(r.text.starts_with("আমি  😀\t"), "{}", r.text);
        assert!(r.text.ends_with("আমি"), "{}", r.text);
        assert_eq!(preview(&p, "").text, "");
        let _ = preview(&p, "``..,,!!??");
    }

    #[test]
    fn preview_never_writes_learned_words() {
        let (_d, p) = root();
        fs::create_dir_all(&p.data_dir).unwrap();
        fs::write(p.learned_file(), r#"{"proshno":"পরশন"}"#).unwrap();
        let before = fs::read(p.learned_file()).unwrap();
        let r = preview(&p, "proshno ami ");
        assert!(r.text.starts_with("পরশন "), "uses the learned pick: {}", r.text);
        assert_eq!(fs::read(p.learned_file()).unwrap(), before);
        let fresh = root();
        preview(&fresh.1, "proshno ami ");
        assert!(!fresh.1.learned_file().exists());
    }

    #[test]
    fn convert_gives_the_bangla_text() {
        let (_d, p) = root();
        assert_eq!(convert(&p, "bangladesh"), "বাংলাদেশ");
        assert_eq!(convert(&p, "বাংলা"), "বাংলা");
    }
    #[test]
    fn word_edits_round_trip() {
        let (_d, p) = root();
        set_word(&p, "autocorrect", "bd", "bangladesh");
        set_word(&p, "autocorrect", "ai", "ami");
        let v: Vec<(String, String, u32, u64)> = serde_json::from_str(&words_json(&p, "autocorrect")).unwrap();
        assert_eq!(v, vec![("ai".into(), "ami".into(), 0, 0), ("bd".into(), "bangladesh".into(), 0, 0)]);
        remove_word(&p, "autocorrect", "ai");
        assert_eq!(serde_json::from_str::<Vec<(String, String, u32, u64)>>(&words_json(&p, "autocorrect")).unwrap().len(), 1);
        clear_words(&p, "autocorrect");
        assert_eq!(words_json(&p, "autocorrect"), "[]");
        assert_eq!(words_json(&p, "nope"), "[]");
    }

    #[test]
    fn word_edits_on_missing_and_broken_files() {
        let (_d, p) = root();
        remove_word(&p, "learned", "x");
        clear_words(&p, "learned");
        assert_eq!(fs::read_to_string(p.learned_file()).unwrap().trim(), "{}");
        fs::write(p.learned_file(), "{broken").unwrap();
        assert_eq!(words_json(&p, "learned"), "[]");
        set_word(&p, "learned", "ami", "আমি");
        let text = fs::read_to_string(p.learned_file()).unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok(), "{text}");
    }

    #[test]
    fn autocorrect_entry_changes_typing() {
        let (_d, p) = root();
        set_word(&p, "autocorrect", "bd", "bangladesh");
        assert_eq!(convert(&p, "bd"), "বাংলাদেশ");
    }

    #[test]
    fn import_is_offered_once() {
        let (_d, p) = root();
        let ob = tempfile::tempdir().unwrap();
        assert!(!import_offer(&p, Some(ob.path())), "nothing to import");
        fs::write(ob.path().join("phonetic-candidate-selection.json"), r#"{"ami":"আমই","proshno":"⁉️"}"#).unwrap();
        assert!(import_offer(&p, Some(ob.path())));
        let msg = import_now(&p, ob.path());
        assert!(msg.contains("1 learned word"), "{msg}");
        assert!(msg.contains("1 emoji"), "{msg}");
        assert!(!import_offer(&p, Some(ob.path())));

        let (_d2, p2) = root();
        skip_import(&p2);
        assert!(!import_offer(&p2, Some(ob.path())));
    }
    #[test]
    fn preview_does_not_touch_real_files() {
        let (_d, p) = root();
        fs::create_dir_all(&p.data_dir).unwrap();
        fs::write(p.autocorrect_file(), "{broken").unwrap();
        preview(&p, "ami ");
        assert_eq!(fs::read_to_string(p.autocorrect_file()).unwrap(), "{broken", "not moved aside");
        assert!(!p.status_file().exists(), "status.json not written");
    }

    #[test]
    fn a_new_engine_error_shows_after_dismissing_an_old_one() {
        let (_d, p) = root();
        let raise = |at| {
            Status { engine_error: Some("Could not save learned words.".into()), engine_error_at: Some(at), ..Status::default() }
                .write(&p.status_file())
        };
        raise(100);
        dismiss_problems(&p);
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["engine_error"], "");
        raise(200);
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["engine_error"], "Could not save learned words.");
    }

    #[test]
    fn set_setting_on_a_non_table_section_is_an_error_not_a_panic() {
        let (_d, p) = root();
        for text in ["suggestions = 1\n", "suggestions = [1]\n", "[[suggestions]]\nemoji = true\n"] {
            fs::write(&p.config_file, text).unwrap();
            assert!(set_setting(&p, "suggestions.emoji", true).is_err(), "{text}");
            assert_eq!(fs::read_to_string(&p.config_file).unwrap(), text);
        }
    }

    #[test]
    fn new_sections_are_written_as_tables() {
        let (_d, p) = root();
        set_setting(&p, "suggestions.emoji", true).unwrap();
        let text = fs::read_to_string(&p.config_file).unwrap();
        assert!(text.contains("[suggestions]"), "{text}");
    }

    #[test]
    fn two_resets_keep_both_backups() {
        let (_d, p) = root();
        fs::write(&p.config_file, "# first").unwrap();
        reset_settings(&p);
        fs::write(&p.config_file, "# second").unwrap();
        reset_settings(&p);
        let backups: Vec<String> = fs::read_dir(p.config_file.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with("config.toml.old-"))
            .map(|e| fs::read_to_string(e.path()).unwrap())
            .collect();
        assert_eq!(backups.len(), 2, "{backups:?}");
    }

    #[test]
    fn editing_a_broken_word_file_keeps_a_backup() {
        let (_d, p) = root();
        fs::create_dir_all(&p.data_dir).unwrap();
        fs::write(p.learned_file(), "{broken but precious").unwrap();
        remove_word(&p, "learned", "x");
        let kept = fs::read_dir(&p.data_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| fs::read_to_string(e.path()).map(|t| t == "{broken but precious").unwrap_or(false));
        assert!(kept, "the broken file was kept somewhere");
    }

    #[test]
    fn new_switches_can_be_set() {
        let (_d, p) = root();
        for key in ["typing.english_digits", "typing.dari", "typing.taka", "typing.learn",
                    "suggestions.next_word", "suggestions.near_spellings", "suggestions.english", "list.number_keys", "list.show_typed"] {
            set_setting(&p, key, false).unwrap_or_else(|e| panic!("{key}: {e}"));
        }
        let s = kolom_core::settings::load(&p.config_file).unwrap();
        assert!(!s.typing.learn && !s.suggestions.next_word && !s.list.show_typed && !s.suggestions.english);
    }

    #[test]
    fn list_size_is_set_within_3_to_9() {
        let (_d, p) = root();
        set_number(&p, "list.size", 5).unwrap();
        assert_eq!(kolom_core::settings::load(&p.config_file).unwrap().list.size, 5);
        assert!(set_number(&p, "list.size", 12).is_err());
        assert!(set_number(&p, "list.size", 2).is_err());
        assert!(set_number(&p, "typing.dari", 1).is_err(), "only list.size is a number");
    }
    #[test]
    fn prefs_default_and_round_trip() {
        let (_d, p) = root();
        assert_eq!(read_prefs(&p).theme, "system");
        assert!(read_prefs(&p).check_updates);
        set_pref(&p, "theme", "dark").unwrap();
        set_pref(&p, "welcomed", "true").unwrap();
        let prefs = read_prefs(&p);
        assert_eq!(prefs.theme, "dark");
        assert!(prefs.welcomed);
        assert!(set_pref(&p, "theme", "purple").is_err());
        assert!(set_pref(&p, "nope", "1").is_err());
    }

    #[test]
    fn broken_app_toml_reads_as_defaults_and_is_kept() {
        let (_d, p) = root();
        std::fs::create_dir_all(app_file(&p).parent().unwrap()).unwrap();
        std::fs::write(app_file(&p), "theme = = =").unwrap();
        assert_eq!(read_prefs(&p).theme, "system");
        let _ = state_json(&p, None, "test");
        assert_eq!(std::fs::read_to_string(app_file(&p)).unwrap(), "theme = = =");
    }

    #[test]
    fn state_has_app_prefs() {
        let (_d, p) = root();
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["app"]["theme"], "system");
    }
    #[test]
    fn rename_keeps_one_entry() {
        let (_d, p) = root();
        set_word(&p, "autocorrect", "bd", "bangladesh");
        rename_word(&p, "autocorrect", "bd", "bdesh", "bangladesh", false).unwrap();
        let v: Vec<(String, String, u32, u64)> = serde_json::from_str(&words_json(&p, "autocorrect")).unwrap();
        assert_eq!(v, vec![("bdesh".into(), "bangladesh".into(), 0, 0)]);
    }

    #[test]
    fn rename_onto_existing_key_is_refused_without_overwrite() {
        let (_d, p) = root();
        set_word(&p, "autocorrect", "a", "ami");
        set_word(&p, "autocorrect", "b", "tumi");
        assert_eq!(rename_word(&p, "autocorrect", "a", "b", "ami", false).unwrap_err(), "exists");
        let v: Vec<(String, String, u32, u64)> = serde_json::from_str(&words_json(&p, "autocorrect")).unwrap();
        assert_eq!(v.len(), 2);
        rename_word(&p, "autocorrect", "a", "b", "ami", true).unwrap();
        let v: Vec<(String, String, u32, u64)> = serde_json::from_str(&words_json(&p, "autocorrect")).unwrap();
        assert_eq!(v, vec![("b".into(), "ami".into(), 0, 0)]);
    }

    #[test]
    fn learned_rows_carry_stats() {
        let (_d, p) = root();
        set_word(&p, "learned", "proshno", "পরশন");
        let mut s = kolom_core::Stats::default();
        s.record("পরশন", 42);
        s.write(&p.stats_file()).unwrap();
        let v: Vec<(String, String, u32, u64)> = serde_json::from_str(&words_json(&p, "learned")).unwrap();
        assert_eq!(v, vec![("proshno".into(), "পরশন".into(), 1, 42)]);
    }
    #[test]
    fn preview_types_like_the_keyboard() {
        let (_d, p) = root();
        // riti writes য় precomposed (U+09DF).
        assert_eq!(preview(&p, "ami banglay gan gai").text, "আমি বাংলা\u{09df} গান গাই");
        assert_eq!(preview(&p, "\\Hello ami").text, "Hello আমি");
        assert_eq!(preview(&p, "line one\nline").text.lines().count(), 2);
        assert!(!p.learned_file().exists());
        assert!(!p.stats_file().exists());
    }
    #[test]
    fn version_compare() {
        assert!(is_newer("0.1.0", "v0.2.0"));
        assert!(is_newer("0.1.0", "0.1.1"));
        assert!(!is_newer("0.1.0", "v0.1.0"));
        assert!(!is_newer("0.2.0", "v0.1.9"));
        assert!(!is_newer("0.1.0", "nonsense"));
        assert!(is_newer("0.9.0", "0.10.0"));
    }

    #[test]
    fn checks_once_a_day_and_only_when_on() {
        let mut p = AppPrefs::default();
        assert!(update_due(&p, 1_000_000));
        p.last_check = 1_000_000;
        assert!(!update_due(&p, 1_000_000 + 3600));
        assert!(update_due(&p, 1_000_000 + 86_400));
        p.check_updates = false;
        assert!(!update_due(&p, 9_999_999));
    }

    #[test]
    fn update_command_without_os_release_is_the_install_line() {
        // macOS has no /etc/os-release; install.sh updates Kolom there.
        assert!(update_command("").contains("install.sh | sh"));
    }

    #[test]
    fn update_command_per_system() {
        assert!(update_command("ID=arch\n").contains("yay -Syu kolom"));
        assert!(update_command("ID=ubuntu\nID_LIKE=debian\n").contains("releases"));
        assert!(update_command("ID=fedora\n").contains("releases"));
        assert!(update_command("ID=cachyos\nID_LIKE=arch\n").contains("yay"));
    }

    #[test]
    fn update_result_ignores_bad_replies() {
        let (_d, p) = root();
        update_result(&p, "not json", 500);
        let prefs = read_prefs(&p);
        assert_eq!(prefs.latest, "");
        assert_eq!(prefs.last_check, 500, "tried; next try tomorrow");
        update_result(&p, r#"{"tag_name": "v9.0.0", "html_url": "x"}"#, 600);
        assert_eq!(read_prefs(&p).latest, "9.0.0");
        let v: serde_json::Value = serde_json::from_str(&state_json(&p, None, "test")).unwrap();
        assert_eq!(v["update"]["newer"], true);
    }

    #[test]
    fn broken_app_toml_is_not_overwritten_by_the_update_check() {
        let (_d, p) = root();
        std::fs::create_dir_all(app_file(&p).parent().unwrap()).unwrap();
        std::fs::write(app_file(&p), "check_updates = = false").unwrap();
        assert!(!update_due_for(&p, 9_999_999), "a broken file may say updates are off");
        update_result(&p, r#"{"tag_name": "v9.0.0"}"#, 600);
        assert_eq!(std::fs::read_to_string(app_file(&p)).unwrap(), "check_updates = = false");
    }

    #[test]
    fn adding_onto_an_existing_shortcut_asks_first() {
        let (_d, p) = root();
        set_word(&p, "autocorrect", "b", "tumi");
        assert_eq!(rename_word(&p, "autocorrect", "", "b", "ami", false).unwrap_err(), "exists");
        rename_word(&p, "autocorrect", "", "c", "ami", false).unwrap();
        let v: Vec<(String, String, u32, u64)> = serde_json::from_str(&words_json(&p, "autocorrect")).unwrap();
        assert_eq!(v.len(), 2);
    }
}
