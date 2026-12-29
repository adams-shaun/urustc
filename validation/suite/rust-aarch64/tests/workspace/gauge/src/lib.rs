//! A crate in the plugin. Other modules know its static and its function by
//! name, so only the global offset table has the addresses that hold for all.

use std::sync::atomic::{AtomicU64, Ordering};

#[unsafe(no_mangle)]
pub static GAUGE_LIMIT: AtomicU64 = AtomicU64::new(10);

#[unsafe(no_mangle)]
pub extern "C" fn gauge_within(number: u64) -> bool {
    number < GAUGE_LIMIT.load(Ordering::Relaxed)
}

pub fn check() -> extern "C" fn(u64) -> bool {
    gauge_within
}
