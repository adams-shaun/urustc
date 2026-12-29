//! Statics with names of their own, in a crate that a library for C uses. The
//! C program and this crate share them.
use std::sync::atomic::{AtomicI32, Ordering};

#[unsafe(no_mangle)]
pub static meter_limit: AtomicI32 = AtomicI32::new(10);

#[unsafe(no_mangle)]
pub static mut meter_readings: [i32; 3] = [4, 5, 6];

/// One that C can't name.
static CALLS: AtomicI32 = AtomicI32::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn meter_within(n: i32) -> i32 {
    CALLS.fetch_add(1, Ordering::Relaxed);
    i32::from(n < meter_limit.load(Ordering::Relaxed))
}

pub fn check() -> extern "C" fn(i32) -> i32 {
    meter_within
}

/// Adds to the last reading.
pub fn read(more: i32) -> i32 {
    unsafe {
        meter_readings[2] += more;
        meter_readings[2]
    }
}

pub fn calls() -> i32 {
    CALLS.load(Ordering::Relaxed)
}
