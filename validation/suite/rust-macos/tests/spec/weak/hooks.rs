//! Definitions that a program may replace.
#![feature(linkage)]

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub extern "C" fn hook(number: i32) -> i32 {
    number
}

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub extern "C" fn hook_of_nobody() -> i32 {
    4
}

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub static HOOK_LIMITS: [i32; 2] = [7, 8];

/// Both calls are made: the body above may not be the one.
pub fn twice(number: i32) -> i32 {
    hook(number) + hook(number)
}

pub fn own() -> i32 {
    hook_of_nobody()
}

pub fn limits() -> [i32; 2] {
    unsafe { (&raw const HOOK_LIMITS).read_volatile() }
}
