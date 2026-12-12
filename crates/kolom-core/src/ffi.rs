use crate::{Paths, Session};
use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

/// Run `f` on the session. If it panics, reset the word, note the problem and
/// return `fallback`. A panic must never reach fcitx5 or ibus.
fn guard<T>(s: *mut Session, fallback: T, f: impl FnOnce(&mut Session) -> T) -> T {
    let Some(session) = (unsafe { s.as_mut() }) else { return fallback };
    match catch_unwind(AssertUnwindSafe(|| f(&mut *session))) {
        Ok(v) => v,
        Err(_) => {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                session.reset();
                session.note_engine_error("The engine crashed on a key. Kolom dropped that word.".into());
            }));
            fallback
        }
    }
}

fn read<T>(s: *const Session, fallback: T, f: impl FnOnce(&Session) -> T) -> T {
    guard(s as *mut Session, fallback, |s| f(s))
}

fn to_c(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

fn new_session(paths: impl FnOnce() -> Paths) -> *mut Session {
    catch_unwind(AssertUnwindSafe(|| Box::into_raw(Box::new(Session::new(paths()))))).unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn kolom_session_new() -> *mut Session {
    new_session(Paths::from_xdg)
}

#[no_mangle]
pub extern "C" fn kolom_session_new_at(root: *const c_char) -> *mut Session {
    if root.is_null() {
        return ptr::null_mut();
    }
    let root = unsafe { CStr::from_ptr(root) }.to_string_lossy().into_owned();
    new_session(|| Paths::under(std::path::Path::new(&root)))
}

#[no_mangle]
pub extern "C" fn kolom_session_free(s: *mut Session) {
    if !s.is_null() {
        drop(unsafe { Box::from_raw(s) });
    }
}

#[no_mangle]
pub extern "C" fn kolom_reset(s: *mut Session) {
    guard(s, (), |s| s.reset())
}

#[no_mangle]
pub extern "C" fn kolom_in_session(s: *const Session) -> bool {
    read(s, false, |s| s.busy())
}

#[no_mangle]
pub extern "C" fn kolom_count(s: *const Session) -> usize {
    read(s, 0, |s| s.view().candidates.len())
}

#[no_mangle]
pub extern "C" fn kolom_candidate(s: *const Session, i: usize) -> *mut c_char {
    match read(s, None, |s| s.view().candidates.get(i).cloned()) {
        Some(text) => to_c(text),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn kolom_selected(s: *const Session) -> usize {
    read(s, 0, |s| s.view().selected)
}

#[no_mangle]
pub extern "C" fn kolom_aux(s: *const Session) -> *mut c_char {
    to_c(read(s, String::new(), |s| s.view().aux.clone()))
}

#[no_mangle]
pub extern "C" fn kolom_lonely(s: *const Session) -> bool {
    read(s, false, |s| s.view().lonely)
}

#[no_mangle]
pub extern "C" fn kolom_horizontal(s: *const Session) -> bool {
    read(s, true, |s| s.settings().list.horizontal)
}

#[no_mangle]
pub extern "C" fn kolom_string_free(p: *mut c_char) {
    if !p.is_null() {
        drop(unsafe { CString::from_raw(p) });
    }
}

use crate::{KeyKind, Mods, Outcome};

fn key_kind(key: u32, ch: u32) -> KeyKind {
    match key {
        0 => char::from_u32(ch).map(KeyKind::Char).unwrap_or(KeyKind::Other),
        1 => KeyKind::Space,
        2 => KeyKind::Enter,
        3 => KeyKind::Escape,
        4 => KeyKind::Backspace,
        5 => KeyKind::Delete,
        6 => KeyKind::Tab,
        7 => KeyKind::Left,
        8 => KeyKind::Right,
        9 => KeyKind::Up,
        10 => KeyKind::Down,
        _ => KeyKind::Other,
    }
}

fn mods(flags: u32) -> Mods {
    Mods { shift: flags & 1 != 0, ctrl: flags & 2 != 0, alt: flags & 4 != 0, private: flags & 8 != 0 }
}

#[no_mangle]
pub extern "C" fn kolom_number_keys(s: *const Session) -> bool {
    read(s, false, |s| s.settings().list.number_keys)
}

#[no_mangle]
pub extern "C" fn kolom_handle(s: *mut Session, key: u32, ch: u32, flags: u32, commit: *mut *mut c_char) -> bool {
    let out = guard(s, Outcome::default(), |s| s.handle(key_kind(key, ch), mods(flags)));
    if !commit.is_null() {
        unsafe { *commit = to_c(out.commit) };
    }
    out.used
}

#[no_mangle]
pub extern "C" fn kolom_pick(s: *mut Session, index: usize, flags: u32) -> *mut c_char {
    to_c(guard(s, String::new(), |s| s.pick(index, mods(flags).private)))
}

#[no_mangle]
pub extern "C" fn kolom_finish(s: *mut Session, flags: u32) -> *mut c_char {
    to_c(guard(s, String::new(), |s| s.finish(mods(flags).private)))
}

#[no_mangle]
pub extern "C" fn kolom_preedit(s: *const Session) -> *mut c_char {
    to_c(read(s, String::new(), |s| s.view().preedit().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Press `key` (kind code, char) and return (commit text, used).
    fn press(s: *mut Session, key: u32, ch: u32, flags: u32) -> (String, bool) {
        let mut commit: *mut c_char = ptr::null_mut();
        let used = kolom_handle(s, key, ch, flags, &mut commit);
        (take(commit), used)
    }

    fn take(p: *mut c_char) -> String {
        assert!(!p.is_null());
        let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
        kolom_string_free(p);
        s
    }

    #[test]
    fn type_and_commit_through_the_c_api() {
        let dir = tempfile::tempdir().unwrap();
        let root = CString::new(dir.path().to_str().unwrap()).unwrap();
        let s = kolom_session_new_at(root.as_ptr());
        assert!(!s.is_null());
        for c in "ami".chars() {
            assert_eq!(press(s, 0, c as u32, 0), (String::new(), true));
        }
        assert!(kolom_in_session(s));
        assert!(kolom_count(s) > 1);
        assert!(!kolom_lonely(s));
        assert_eq!(take(kolom_aux(s)), "ami");
        assert_eq!(take(kolom_candidate(s, kolom_selected(s))), "আমি");
        assert!(kolom_candidate(s, 999).is_null());
        assert!(kolom_horizontal(s));
        assert_eq!(take(kolom_preedit(s)), "আমি");
        assert_eq!(press(s, 1, 0, 0), ("আমি".to_string(), false), "space types and passes");
        assert!(kolom_in_session(s), "next-word list shown");
        assert_eq!(kolom_selected(s), kolom_count(s), "with no highlight");
        assert_eq!(take(kolom_preedit(s)), "");
        assert_eq!(press(s, 1, 0, 0), (String::new(), false), "space closes it and passes");
        assert!(!kolom_in_session(s));
        assert_eq!(press(s, 0, 0xD800, 0), (String::new(), false), "not a valid char");
        kolom_session_free(s);
    }

    #[test]
    fn null_session_is_safe() {
        let s = ptr::null_mut();
        assert_eq!(press(s, 0, 'a' as u32, 0), (String::new(), false));
        assert_eq!(take(kolom_pick(s, 0, 0)), "");
        assert_eq!(take(kolom_finish(s, 0)), "");
        assert_eq!(take(kolom_preedit(s)), "");
        kolom_reset(s);
        assert!(!kolom_in_session(s));
        assert_eq!(kolom_count(s), 0);
        kolom_session_free(s);
        kolom_string_free(ptr::null_mut());
    }

    #[test]
    fn a_panic_is_caught_and_the_word_is_reset() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = Session::new(Paths::under(dir.path()));
        session.key('a', 0);
        let s: *mut Session = &mut session;
        let r = guard(s, 7, |_| -> i32 { panic!("boom") });
        assert_eq!(r, 7);
        assert!(!session.in_session());
        assert!(session.status().engine_error.is_some());
    }
    #[test]
    fn private_commit_through_the_c_api() {
        let dir = tempfile::tempdir().unwrap();
        let root = CString::new(dir.path().to_str().unwrap()).unwrap();
        let s = kolom_session_new_at(root.as_ptr());
        for c in "proshno".chars() {
            press(s, 0, c as u32, 0);
        }
        assert_eq!(take(kolom_pick(s, 2, 8)), "পরশন");
        assert!(!dir.path().join("data/phonetic-candidate-selection.json").exists());
        kolom_session_free(s);
    }
}
