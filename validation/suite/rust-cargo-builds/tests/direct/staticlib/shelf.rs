//! A static library for C: it prints, allocates, unwinds and starts a thread.
use std::ffi::{CStr, c_char};
use std::panic::catch_unwind;

/// Prints `text` in capitals and returns its length.
///
/// # Safety
/// `text` is a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shelf_label(text: *const c_char) -> usize {
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    println!("{} {}", tally::next(), text.to_uppercase());
    text.len()
}

/// The element `at` of a slice, or -1 where there is none.
///
/// # Safety
/// `numbers` points to `count` numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shelf_at(numbers: *const i32, count: usize, at: usize) -> i32 {
    let numbers = unsafe { std::slice::from_raw_parts(numbers, count) };
    tally::next();
    catch_unwind(|| numbers[at]).unwrap_or(-1)
}

#[unsafe(no_mangle)]
pub extern "C" fn shelf_sum(count: u32) -> u64 {
    let halves = [1, 2].map(|start| {
        std::thread::spawn(move || (start..=count).step_by(2).map(u64::from).sum::<u64>())
    });
    halves.into_iter().map(|half| half.join().unwrap()).sum()
}

#[unsafe(no_mangle)]
pub static SHELF_VERSION: u32 = 3;
