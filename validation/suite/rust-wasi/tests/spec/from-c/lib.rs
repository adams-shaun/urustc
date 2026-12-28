//! A static library for a C program, which brings its own `main` and startup
//! file. The C library is the one of the program.
use std::collections::BTreeMap;
use std::ffi::{CStr, c_char, c_int};
use std::sync::Mutex;

static WORDS: Mutex<BTreeMap<String, u32>> = Mutex::new(BTreeMap::new());

/// Counts `word` and returns how often it was there.
///
/// # Safety
/// `word` is a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn word_seen(word: *const c_char) -> u32 {
    let word = unsafe { CStr::from_ptr(word) }.to_string_lossy();
    let mut words = WORDS.lock().unwrap();
    let times = words.entry(word.into_owned()).or_default();
    *times += 1;
    *times
}

/// Hands each word to a function of the C program, in order.
#[unsafe(no_mangle)]
pub extern "C" fn word_each(show: extern "C" fn(*const u8, usize, u32) -> c_int) -> c_int {
    let words = WORDS.lock().unwrap();
    words
        .iter()
        .map(|(word, times)| show(word.as_ptr(), word.len(), *times))
        .sum()
}

/// C has no arguments of its own to give: the standard library asks the host.
#[unsafe(no_mangle)]
pub extern "C" fn word_arguments() -> u32 {
    println!("{:?}", std::env::args().skip(1).collect::<Vec<_>>());
    std::env::args().count() as u32
}
