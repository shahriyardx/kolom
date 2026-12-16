//! Kolom and the input-method frameworks: is Kolom added, and add it.
use std::process::Command;

fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(cmd).args(args).output().map_err(|e| format!("{cmd}: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// macOS: the input method's bundle id (bridges/macos/Info.plist).
pub const MAC_BUNDLE_ID: &str = "io.github.shahriyardx.inputmethod.Kolom";

/// macOS: `enabled` is `defaults read com.apple.HIToolbox AppleEnabledInputSources`.
pub fn mac_state(enabled: Option<&str>) -> &'static str {
    if enabled.is_some_and(|t| t.contains(MAC_BUNDLE_ID)) { "macos-ready" } else { "macos-missing" }
}

/// macOS: the input method adds and turns on itself (`Kolom --install`).
pub fn add_to_macos(exe: &std::path::Path) -> Result<String, String> {
    run(&exe.to_string_lossy(), &["--install"]).map_err(|e| {
        let why = if e.is_empty() { "macOS did not turn Kolom on.".to_owned() } else { e };
        format!("{why} Add Kolom in System Settings → Keyboard → Input Sources → Edit.")
    })
}

fn mac_exe() -> std::path::PathBuf {
    dirs::home_dir().unwrap_or_default().join("Library/Input Methods/Kolom.app/Contents/MacOS/Kolom")
}

/// `'a', 'b'` inside `[...]`: the quoted strings, in order.
pub fn parse_gvariant_strings(s: &str) -> Vec<String> {
    s.split('\'').skip(1).step_by(2).map(str::to_owned).collect()
}

/// `('us', [('keyboard-us', ''), ...])` → ("us", [("keyboard-us", ""), ...]).
pub fn parse_fcitx5_group(s: &str) -> Option<(String, Vec<(String, String)>)> {
    let mut strings = parse_gvariant_strings(s).into_iter();
    let layout = strings.next()?;
    let rest: Vec<String> = strings.collect();
    Some((layout, rest.chunks(2).map(|p| (p[0].clone(), p.get(1).cloned().unwrap_or_default())).collect()))
}

const FCITX: [&str; 6] = ["call", "--session", "--dest", "org.fcitx.Fcitx5", "--object-path", "/controller"];

fn fcitx(method: &str, args: &[&str]) -> Result<String, String> {
    let m = format!("org.fcitx.Fcitx.Controller1.{method}");
    let mut all: Vec<&str> = FCITX.to_vec();
    all.extend(["--method", &m]);
    all.extend(args);
    run("gdbus", &all)
}

pub fn add_to_fcitx5() -> Result<String, String> {
    let group = fcitx("CurrentInputMethodGroup", &[])
        .map_err(|_| "fcitx5 is not running. Start it, then try again.".to_string())?;
    let group = parse_gvariant_strings(&group).into_iter().next().unwrap_or_else(|| "Default".into());
    let info = fcitx("InputMethodGroupInfo", &[&group])?;
    let (layout, mut ims) = parse_fcitx5_group(&info).ok_or("fcitx5 gave an answer Kolom does not understand.")?;
    if ims.iter().any(|(im, _)| im == "kolom") {
        return Ok("Kolom is already in fcitx5.".into());
    }
    ims.push(("kolom".into(), String::new()));
    let list = format!(
        "[{}]",
        ims.iter().map(|(im, l)| format!("('{im}', '{l}')")).collect::<Vec<_>>().join(", ")
    );
    fcitx("SetInputMethodGroupInfo", &[&group, &layout, &list])?;
    Ok("Kolom is added to fcitx5. Switch to it with your input method key (often Ctrl+Space).".into())
}

fn gsettings_list(schema: &str, key: &str) -> Option<String> {
    run("gsettings", &["get", schema, key]).ok()
}

pub fn add_to_ibus() -> Result<String, String> {
    let engines = gsettings_list("org.freedesktop.ibus.general", "preload-engines")
        .ok_or("ibus is not installed or not set up.")?;
    let mut list = parse_gvariant_strings(&engines);
    // An empty list means "the keyboard layout": keep one, or Kolom would be
    // the only way to type. ponytail: US layout; read the real one if users ask.
    if list.is_empty() {
        list.push("xkb:us::eng".into());
    }
    if !list.iter().any(|e| e == "kolom") {
        list.push("kolom".into());
        let v = format!("[{}]", list.iter().map(|e| format!("'{e}'")).collect::<Vec<_>>().join(", "));
        run("gsettings", &["set", "org.freedesktop.ibus.general", "preload-engines", &v])?;
    }
    // GNOME keeps its own list of input sources.
    if let Some(sources) = gsettings_list("org.gnome.desktop.input-sources", "sources") {
        let s = parse_gvariant_strings(&sources);
        let mut pairs: Vec<(String, String)> = s.chunks(2).map(|p| (p[0].clone(), p.get(1).cloned().unwrap_or_default())).collect();
        if pairs.is_empty() {
            pairs.push(("xkb".into(), "us".into()));
        }
        if !pairs.iter().any(|(k, v)| k == "ibus" && v == "kolom") {
            let mut all: Vec<String> = pairs.iter().map(|(k, v)| format!("('{k}', '{v}')")).collect();
            all.push("('ibus', 'kolom')".into());
            run("gsettings", &["set", "org.gnome.desktop.input-sources", "sources", &format!("[{}]", all.join(", "))])?;
        }
    }
    Ok("Kolom is added to your input sources. Switch to it with Super+Space.".into())
}

/// Is fcitx5 running (its name on the session bus)?
fn fcitx5_running() -> bool {
    run("gdbus", &[
        "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
        "--method", "org.freedesktop.DBus.NameHasOwner", "org.fcitx.Fcitx5",
    ])
    .is_ok_and(|o| o.contains("true"))
}

/// Add Kolom to the running framework: macOS input sources, else fcitx5 when it runs, else ibus.
pub fn add_kolom() -> Result<String, String> {
    if cfg!(target_os = "macos") {
        add_to_macos(&mac_exe())
    } else if fcitx5_running() {
        add_to_fcitx5()
    } else {
        add_to_ibus()
    }
}

fn fcitx5_profile() -> Option<String> {
    std::fs::read_to_string(dirs::config_dir()?.join("fcitx5/profile")).ok()
}

/// fcitx5: Some(has kolom) when fcitx5 is set up. ibus: the same.
pub fn pick_state(fcitx5: Option<bool>, ibus: Option<bool>) -> &'static str {
    match (fcitx5, ibus) {
        (Some(true), _) => "fcitx5-ready",
        (_, Some(true)) => "ibus-ready",
        (Some(false), _) => "fcitx5-missing",
        (None, Some(false)) => "ibus-missing",
        (None, None) => "none",
    }
}

/// Checked at start and when the window is activated, not on every refresh.
pub fn state() -> &'static str {
    if cfg!(target_os = "macos") {
        return mac_state(run("defaults", &["read", "com.apple.HIToolbox", "AppleEnabledInputSources"]).ok().as_deref());
    }
    // Only the running fcitx5 counts: a leftover profile must not hide ibus.
    let fcitx5 = fcitx5_running().then(|| fcitx5_profile().is_some_and(|t| t.lines().any(|l| l.trim() == "Name=kolom")));
    let ibus = gsettings_list("org.freedesktop.ibus.general", "preload-engines").map(|t| t.contains("'kolom'"));
    pick_state(fcitx5, ibus)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex;

    // PATH is process-wide: tests that change it take turns.
    static PATH_LOCK: Mutex<()> = Mutex::new(());

    /// A fake `name` that logs its arguments and prints `reply` for calls containing `when`.
    fn fake(dir: &std::path::Path, name: &str, replies: &[(&str, &str)], fail_on: Option<&str>) {
        let mut script = String::from("#!/bin/sh\necho \"$*\" >> \"$FAKE_LOG\"\n");
        if let Some(f) = fail_on {
            script += &format!("case \"$*\" in *{f}*) echo 'Error: no such name' >&2; exit 1;; esac\n");
        }
        for (when, reply) in replies {
            script += &format!("case \"$*\" in *\"{when}\"*) printf '%s\\n' \"{reply}\"; exit 0;; esac\n");
        }
        let path = dir.join(name);
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn mac_state_finds_kolom_in_the_enabled_sources() {
        let on = r#"( { "Bundle ID" = "io.github.shahriyardx.inputmethod.Kolom"; InputSourceKind = "Keyboard Input Method"; } )"#;
        assert_eq!(mac_state(Some(on)), "macos-ready");
        assert_eq!(mac_state(Some(r#"( { "KeyboardLayout Name" = "U.S."; } )"#)), "macos-missing");
        assert_eq!(mac_state(None), "macos-missing");
    }

    fn script(dir: &std::path::Path, body: &str) -> std::path::PathBuf {
        let p = dir.join("Kolom");
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn add_to_macos_says_what_the_input_method_said() {
        let dir = tempfile::tempdir().unwrap();
        let ok = script(dir.path(), r#"[ "$1" = --install ] && echo "Kolom is on." "#);
        assert_eq!(add_to_macos(&ok).unwrap(), "Kolom is on.");
    }

    #[test]
    fn add_to_macos_failure_points_to_system_settings() {
        let dir = tempfile::tempdir().unwrap();
        let bad = script(dir.path(), "echo 'macOS did not add Kolom (error -50).' >&2; exit 1");
        let e = add_to_macos(&bad).unwrap_err();
        assert!(e.contains("error -50") && e.contains("Input Sources"), "{e}");
        let e = add_to_macos(&dir.path().join("missing")).unwrap_err();
        assert!(e.contains("Input Sources"), "{e}");
    }

    fn with_path<T>(dir: &std::path::Path, f: impl FnOnce() -> T) -> T {
        let _g = PATH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::env::var_os("PATH").unwrap_or_default();
        std::env::set_var("PATH", format!("{}:{}", dir.display(), old.to_string_lossy()));
        std::env::set_var("FAKE_LOG", dir.join("log"));
        let out = f();
        std::env::set_var("PATH", old);
        out
    }

    #[test]
    fn parses_fcitx5_group_info() {
        let (layout, ims) = parse_fcitx5_group("('us', [('keyboard-us', ''), ('mozc', 'jp')])").unwrap();
        assert_eq!(layout, "us");
        assert_eq!(ims, vec![("keyboard-us".to_string(), String::new()), ("mozc".into(), "jp".into())]);
        assert_eq!(parse_gvariant_strings("['xkb:us::eng', 'kolom']"), vec!["xkb:us::eng", "kolom"]);
        assert!(parse_gvariant_strings("@as []").is_empty());
    }

    #[test]
    fn adds_kolom_to_the_current_fcitx5_group() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gdbus", &[
            ("CurrentInputMethodGroup", "('Default',)"),
            ("InputMethodGroupInfo", "('us', [('keyboard-us', '')])"),
            ("SetInputMethodGroupInfo", "()"),
        ], Some("GetInputMethodGroupInfo"));
        let msg = with_path(dir.path(), || add_to_fcitx5()).unwrap();
        assert!(msg.contains("fcitx5"), "{msg}");
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(log.contains("SetInputMethodGroupInfo Default us [('keyboard-us', ''), ('kolom', '')]"), "{log}");
    }

    #[test]
    fn adding_twice_lists_kolom_once() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gdbus", &[
            ("CurrentInputMethodGroup", "('Default',)"),
            ("InputMethodGroupInfo", "('us', [('keyboard-us', ''), ('kolom', '')])"),
        ], Some("GetInputMethodGroupInfo"));
        with_path(dir.path(), || add_to_fcitx5()).unwrap();
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(!log.contains("SetInputMethodGroupInfo"), "{log}");

        fake(dir.path(), "gsettings", &[("preload-engines", "['xkb:us::eng', 'kolom']"), ("input-sources", "[('xkb', 'us'), ('ibus', 'kolom')]")], None);
        with_path(dir.path(), || add_to_ibus()).unwrap();
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(!log.contains("set "), "{log}");
    }

    #[test]
    fn add_to_fcitx5_reports_a_failed_call() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gdbus", &[], Some("CurrentInputMethodGroup"));
        let err = with_path(dir.path(), || add_to_fcitx5()).unwrap_err();
        assert!(err.contains("fcitx5 is not running"), "{err}");
    }

    #[test]
    fn adds_kolom_to_ibus_and_gnome() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gsettings", &[
            ("get org.freedesktop.ibus.general preload-engines", "['xkb:us::eng']"),
            ("get org.gnome.desktop.input-sources sources", "[('xkb', 'us')]"),
            ("set ", ""),
        ], None);
        with_path(dir.path(), || add_to_ibus()).unwrap();
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(log.contains("set org.freedesktop.ibus.general preload-engines ['xkb:us::eng', 'kolom']"), "{log}");
        assert!(log.contains("set org.gnome.desktop.input-sources sources [('xkb', 'us'), ('ibus', 'kolom')]"), "{log}");
    }

    #[test]
    fn ime_state_checks_both() {
        // fcitx5 profile without Kolom, but ibus has it: ibus-ready (fix 41).
        assert_eq!(pick_state(Some(false), Some(true)), "ibus-ready");
        assert_eq!(pick_state(Some(true), Some(false)), "fcitx5-ready");
        assert_eq!(pick_state(Some(false), None), "fcitx5-missing");
        assert_eq!(pick_state(None, Some(false)), "ibus-missing");
        assert_eq!(pick_state(None, None), "none");
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn add_kolom_uses_ibus_when_fcitx5_is_not_running() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gdbus", &[("NameHasOwner", "(false,)")], None);
        fake(dir.path(), "gsettings", &[
            ("get org.freedesktop.ibus.general preload-engines", "['xkb:us::eng']"),
            ("set ", ""),
        ], Some("input-sources"));
        with_path(dir.path(), || add_kolom()).unwrap();
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(log.contains("set org.freedesktop.ibus.general preload-engines"), "{log}");
        assert!(!log.contains("CurrentInputMethodGroup"), "{log}");
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn add_kolom_uses_fcitx5_when_it_runs() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gdbus", &[
            ("NameHasOwner", "(true,)"),
            ("CurrentInputMethodGroup", "('Default',)"),
            ("InputMethodGroupInfo", "('us', [('keyboard-us', '')])"),
            ("SetInputMethodGroupInfo", "()"),
        ], Some("GetInputMethodGroupInfo"));
        with_path(dir.path(), || add_kolom()).unwrap();
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(log.contains("SetInputMethodGroupInfo"), "{log}");
    }

    #[test]
    fn empty_ibus_lists_keep_a_keyboard_layout() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "gsettings", &[
            ("get org.freedesktop.ibus.general preload-engines", "@as []"),
            ("get org.gnome.desktop.input-sources sources", "@a(ss) []"),
            ("set ", ""),
        ], None);
        with_path(dir.path(), || add_to_ibus()).unwrap();
        let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
        assert!(log.contains("preload-engines ['xkb:us::eng', 'kolom']"), "{log}");
        assert!(log.contains("sources [('xkb', 'us'), ('ibus', 'kolom')]"), "{log}");
    }
}
