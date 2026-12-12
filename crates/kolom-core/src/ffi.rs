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
pub extern "C" fn kolom_key(s: *mut Session, ch: u32, highlighted: usize) -> bool {
    let Some(c) = char::from_u32(ch) else { return false };
    guard(s, false, |s| s.key(c, highlighted))
}

#[no_mangle]
pub extern "C" fn kolom_backspace(s: *mut Session, ctrl: bool) -> bool {
    guard(s, false, |s| s.backspace(ctrl))
}

#[no_mangle]
pub extern "C" fn kolom_commit(s: *mut Session, index: usize) -> *mut c_char {
    to_c(guard(s, String::new(), |s| s.commit(index)))
}

#[no_mangle]
pub extern "C" fn kolom_commit_private(s: *mut Session, index: usize) -> *mut c_char {
    to_c(guard(s, String::new(), |s| s.commit_private(index)))
}

#[no_mangle]
pub extern "C" fn kolom_reset(s: *mut Session) {
    guard(s, (), |s| s.reset())
}

#[no_mangle]
pub extern "C" fn kolom_in_session(s: *const Session) -> bool {
    read(s, false, |s| s.in_session())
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
pub extern "C" fn kolom_enter_commits(s: *const Session) -> bool {
    read(s, true, |s| s.settings().list.enter_commits)
}

#[no_mangle]
pub extern "C" fn kolom_string_free(p: *mut c_char) {
    if !p.is_null() {
        drop(unsafe { CString::from_raw(p) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            assert!(kolom_key(s, c as u32, kolom_selected(s)));
        }
        assert!(kolom_in_session(s));
        assert!(kolom_count(s) > 1);
        assert!(!kolom_lonely(s));
        assert_eq!(take(kolom_aux(s)), "ami");
        assert_eq!(take(kolom_candidate(s, kolom_selected(s))), "আমি");
        assert!(kolom_candidate(s, 999).is_null());
        assert!(kolom_horizontal(s));
        assert!(kolom_enter_commits(s));
        assert_eq!(take(kolom_commit(s, kolom_selected(s))), "আমি");
        assert!(!kolom_in_session(s));
        assert!(!kolom_key(s, ' ' as u32, 0));
        assert!(!kolom_key(s, 0xD800, 0), "not a valid char");
        kolom_session_free(s);
    }

    #[test]
    fn null_session_is_safe() {
        let s = ptr::null_mut();
        assert!(!kolom_key(s, 'a' as u32, 0));
        assert!(!kolom_backspace(s, false));
        assert_eq!(take(kolom_commit(s, 0)), "");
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
            kolom_key(s, c as u32, kolom_selected(s));
        }
        assert_eq!(take(kolom_commit_private(s, 2)), "পরশন");
        assert!(!dir.path().join("data/phonetic-candidate-selection.json").exists());
        assert_eq!(take(kolom_commit_private(std::ptr::null_mut(), 0)), "");
        kolom_session_free(s);
    }
}
