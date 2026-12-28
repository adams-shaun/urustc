//! A dependency of the static library. Its code has to be in the archive too.
use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: AtomicU32 = AtomicU32::new(0);

pub fn next() -> u32 {
    CALLS.fetch_add(1, Ordering::Relaxed) + 1
}

/// C calls this one directly: nothing in the library itself does.
#[unsafe(no_mangle)]
pub extern "C" fn tally_calls() -> u32 {
    CALLS.load(Ordering::Relaxed)
}
