//! A library that is not asked for: the program names none of its functions.
//! What it keeps runs all the same, as one of its items is used.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub static ORDER: AtomicU32 = AtomicU32::new(0);

pub fn step(number: u32) {
    ORDER.store(ORDER.load(Relaxed) * 10 + number, Relaxed);
}

extern "C" fn first() {
    step(1);
}

/// The startup code calls what the sections `.CRT$XCA` to `.CRT$XCZ` have, in
/// the order of their names.
#[used]
#[unsafe(link_section = ".CRT$XCB")]
static FIRST: extern "C" fn() = first;
