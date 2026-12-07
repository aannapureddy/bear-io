//! Where the save text lives. Every failure is swallowed: no storage means no memory,
//! never a crash.
//!
//! - Browser: `localStorage`, through a tiny JS plugin in `web/index.html` (macroquad has
//!   no storage API). It is optional: if it is missing the import is stubbed and loading
//!   just returns nothing.
//! - Native: a text file, `~/.bear-io/save.txt` (`%USERPROFILE%` on Windows).

use bear_core::Save;

const KEY: &str = "bear-io-save";

pub fn load() -> Save {
    read().map(|t| Save::parse(&t)).unwrap_or_default()
}

pub fn store(save: &Save) {
    write(&save.to_text());
}

#[cfg(not(target_arch = "wasm32"))]
fn path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(
        std::path::Path::new(&home)
            .join(".bear-io")
            .join("save.txt"),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn read() -> Option<String> {
    // BEARIO_SAVE overrides the location (tests and screenshots use a scratch file).
    let p = std::env::var_os("BEARIO_SAVE")
        .map(std::path::PathBuf::from)
        .or_else(path)?;
    std::fs::read_to_string(p).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write(text: &str) {
    let Some(p) = std::env::var_os("BEARIO_SAVE")
        .map(std::path::PathBuf::from)
        .or_else(path)
    else {
        return;
    };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, text);
}

#[cfg(target_arch = "wasm32")]
extern "C" {
    /// Copies the stored value for `key` into `out` (at most `cap` bytes); returns its
    /// length, or -1 if there is none or storage is unavailable.
    fn bear_storage_get(key: *const u8, key_len: usize, out: *mut u8, cap: usize) -> i32;
    fn bear_storage_set(key: *const u8, key_len: usize, val: *const u8, val_len: usize);
}

#[cfg(target_arch = "wasm32")]
fn read() -> Option<String> {
    let mut buf = vec![0u8; 512];
    // SAFETY: the pointers and lengths describe live buffers for the duration of the call.
    let n = unsafe { bear_storage_get(KEY.as_ptr(), KEY.len(), buf.as_mut_ptr(), buf.len()) };
    if n < 0 || n as usize > buf.len() {
        return None;
    }
    buf.truncate(n as usize);
    String::from_utf8(buf).ok()
}

#[cfg(target_arch = "wasm32")]
fn write(text: &str) {
    // SAFETY: as above.
    unsafe { bear_storage_set(KEY.as_ptr(), KEY.len(), text.as_ptr(), text.len()) };
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
const _: &str = KEY; // the key is only used by the browser build

#[cfg(test)]
mod tests {
    use super::*;
    use bear_core::Hero;

    #[test]
    fn a_save_survives_a_trip_through_the_file_and_a_missing_file_is_just_a_fresh_start() {
        let dir = std::env::temp_dir().join(format!("beario-test-{}", std::process::id()));
        let file = dir.join("nested").join("save.txt");
        // Single test touching the env var, so no race with other tests.
        std::env::set_var("BEARIO_SAVE", &file);
        assert_eq!(load(), Save::default(), "nothing saved yet");
        let mut save = Save::default();
        save.set_hero(Hero::Bear);
        save.record_win(bear_core::LevelId::Docks, 12_345);
        store(&save);
        assert_eq!(load(), save);
        std::fs::write(&file, "\u{0}garbage\u{ff}").unwrap();
        assert_eq!(load(), Save::default(), "a corrupt file is ignored");
        std::env::set_var("BEARIO_SAVE", dir.join("blocked").join("x").join(".."));
        store(&save); // an unwritable path must not panic
        let _ = std::fs::remove_dir_all(dir);
        std::env::remove_var("BEARIO_SAVE");
    }
}
