//! The `Backend` QML singleton: a thin wrapper over `app`.
use crate::{app, ime};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use kolom_core::Paths;
use std::path::PathBuf;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// Settings, problems and offers for QML, as one JSON object (see app::state_json).
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, state)]
        /// Start page id from $KOLOM_PAGE ("" = General).
        #[qproperty(QString, page, READ, CONSTANT)]
        /// Screenshot path from $KOLOM_SHOT: save the window there and quit.
        #[qproperty(QString, shot, READ, CONSTANT)]
        /// "light" or "dark" from $KOLOM_THEME; "" follows the system.
        #[qproperty(QString, theme, READ, CONSTANT)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Backend>);
        #[qinvokable]
        fn set(self: Pin<&mut Backend>, key: &QString, on: bool) -> QString;
        #[qinvokable]
        #[cxx_name = "setNumber"]
        fn set_number(self: Pin<&mut Backend>, key: &QString, value: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "setPref"]
        fn set_pref(self: Pin<&mut Backend>, key: &QString, value: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "updateResult"]
        fn update_result(self: Pin<&mut Backend>, body: &QString);
        #[qinvokable]
        #[cxx_name = "resetSettings"]
        fn reset_settings(self: Pin<&mut Backend>);
        #[qinvokable]
        #[cxx_name = "dismissProblems"]
        fn dismiss_problems(self: Pin<&mut Backend>);
        #[qinvokable]
        #[cxx_name = "importOpenBangla"]
        fn import_open_bangla(self: Pin<&mut Backend>) -> QString;
        #[qinvokable]
        #[cxx_name = "skipImport"]
        fn skip_import(self: Pin<&mut Backend>);
        #[qinvokable]
        #[cxx_name = "refreshIme"]
        fn refresh_ime(self: Pin<&mut Backend>);
        #[qinvokable]
        #[cxx_name = "addKolom"]
        fn add_kolom(self: Pin<&mut Backend>) -> QString;
        #[qinvokable]
        #[cxx_name = "openImeSettings"]
        fn open_ime_settings(self: &Backend);
        #[qinvokable]
        fn words(self: &Backend, kind: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setWord"]
        fn set_word(self: &Backend, kind: &QString, typed: &QString, value: &QString);
        #[qinvokable]
        #[cxx_name = "renameWord"]
        fn rename_word(self: &Backend, kind: &QString, old: &QString, renamed: &QString, value: &QString, overwrite: bool) -> QString;
        #[qinvokable]
        #[cxx_name = "removeWord"]
        fn remove_word(self: &Backend, kind: &QString, typed: &QString);
        #[qinvokable]
        #[cxx_name = "clearWords"]
        fn clear_words(self: &Backend, kind: &QString);
        #[qinvokable]
        fn preview(self: &Backend, text: &QString) -> QString;
        #[qinvokable]
        fn convert(self: &Backend, text: &QString) -> QString;
    }
}

pub struct BackendRust {
    state: QString,
    page: QString,
    shot: QString,
    theme: QString,
    paths: Paths,
    openbangla: Option<PathBuf>,
    /// Input-method state (ime::state); checked at start and when the window
    /// becomes active, not every refresh (it runs gsettings).
    ime: String,
}

/// The input-method state: "test" under KOLOM_ROOT, $KOLOM_IME to force one
/// for screenshots.
fn ime_now() -> String {
    if let Ok(forced) = std::env::var("KOLOM_IME") {
        return forced;
    }
    if std::env::var_os("KOLOM_ROOT").is_some() {
        return "test".into();
    }
    ime::state().into()
}

fn env(name: &str) -> QString {
    QString::from(&std::env::var(name).unwrap_or_default())
}

impl Default for BackendRust {
    fn default() -> Self {
        let paths = app::paths();
        let openbangla = std::env::var_os("KOLOM_OPENBANGLA_DIR")
            .map(PathBuf::from)
            .or_else(kolom_core::import::openbangla_dir);
        let ime = ime_now();
        BackendRust {
            state: QString::from(&app::state_json(&paths, openbangla.as_deref(), &ime)),
            page: env("KOLOM_PAGE"),
            shot: env("KOLOM_SHOT"),
            theme: env("KOLOM_THEME"),
            paths,
            openbangla,
            ime,
        }
    }
}

impl qobject::Backend {
    fn refresh(mut self: Pin<&mut Self>) {
        let rust = self.rust();
        let state = QString::from(&app::state_json(&rust.paths, rust.openbangla.as_deref(), &rust.ime));
        if &state != self.state() {
            self.as_mut().set_state(state);
        }
    }

    /// Returns "" or an error message for people.
    fn set(mut self: Pin<&mut Self>, key: &QString, on: bool) -> QString {
        let result = app::set_setting(&self.rust().paths, &key.to_string(), on);
        self.as_mut().refresh();
        QString::from(&result.err().unwrap_or_default())
    }

    /// Returns "" or an error message for people.
    fn set_number(mut self: Pin<&mut Self>, key: &QString, value: i32) -> QString {
        let result = app::set_number(&self.rust().paths, &key.to_string(), value.into());
        self.as_mut().refresh();
        QString::from(&result.err().unwrap_or_default())
    }

    /// Returns "" or an error message for people.
    fn set_pref(mut self: Pin<&mut Self>, key: &QString, value: &QString) -> QString {
        let result = app::set_pref(&self.rust().paths, &key.to_string(), &value.to_string());
        self.as_mut().refresh();
        QString::from(&result.err().unwrap_or_default())
    }

    /// The GitHub reply to the update check ("" when it failed).
    fn update_result(mut self: Pin<&mut Self>, body: &QString) {
        app::update_result(&self.rust().paths, &body.to_string(), kolom_core::files::now_secs());
        self.as_mut().refresh();
    }

    fn reset_settings(mut self: Pin<&mut Self>) {
        app::reset_settings(&self.rust().paths);
        self.as_mut().refresh();
    }

    fn dismiss_problems(mut self: Pin<&mut Self>) {
        app::dismiss_problems(&self.rust().paths);
        self.as_mut().refresh();
    }

    fn import_open_bangla(mut self: Pin<&mut Self>) -> QString {
        let msg = match self.rust().openbangla.clone() {
            Some(dir) => app::import_now(&self.rust().paths, &dir),
            None => "OpenBangla's folder was not found.".to_string(),
        };
        self.as_mut().refresh();
        QString::from(&msg)
    }

    fn skip_import(mut self: Pin<&mut Self>) {
        app::skip_import(&self.rust().paths);
        self.as_mut().refresh();
    }

    fn refresh_ime(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().ime = ime_now();
        self.refresh();
    }

    /// Returns a message for people: what was done, or what went wrong.
    fn add_kolom(mut self: Pin<&mut Self>) -> QString {
        let message = match ime::add_kolom() {
            Ok(m) => m,
            Err(e) => e,
        };
        self.as_mut().refresh_ime();
        QString::from(&message)
    }

    fn open_ime_settings(&self) {
        let ime = &self.rust().ime;
        let (cmd, args): (&str, &[&str]) = if ime.starts_with("macos") {
            ("open", &["x-apple.systempreferences:com.apple.Keyboard-Settings.extension"])
        } else if ime.starts_with("fcitx5") {
            ("fcitx5-configtool", &[])
        } else {
            ("gnome-control-center", &["keyboard"])
        };
        // Wait in a thread so the closed tool leaves no zombie process.
        if let Ok(mut child) = std::process::Command::new(cmd).args(args).spawn() {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }

    fn words(&self, kind: &QString) -> QString {
        QString::from(&app::words_json(&self.rust().paths, &kind.to_string()))
    }

    fn set_word(&self, kind: &QString, typed: &QString, value: &QString) {
        app::set_word(&self.rust().paths, &kind.to_string(), &typed.to_string(), &value.to_string());
    }

    /// "" when done, "exists" when `renamed` is taken and `!overwrite`, else an error.
    fn rename_word(&self, kind: &QString, old: &QString, renamed: &QString, value: &QString, overwrite: bool) -> QString {
        let r = app::rename_word(&self.rust().paths, &kind.to_string(), &old.to_string(), &renamed.to_string(), &value.to_string(), overwrite);
        QString::from(&r.err().unwrap_or_default())
    }

    fn remove_word(&self, kind: &QString, typed: &QString) {
        app::remove_word(&self.rust().paths, &kind.to_string(), &typed.to_string());
    }

    fn clear_words(&self, kind: &QString) {
        app::clear_words(&self.rust().paths, &kind.to_string());
    }

    fn preview(&self, text: &QString) -> QString {
        let p = app::preview(&self.rust().paths, &text.to_string());
        QString::from(&serde_json::to_string(&p).unwrap_or_default())
    }

    fn convert(&self, text: &QString) -> QString {
        QString::from(&app::convert(&self.rust().paths, &text.to_string()))
    }
}
