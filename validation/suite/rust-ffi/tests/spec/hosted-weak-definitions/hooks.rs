//! Definitions that a program may replace.
#![feature(linkage)]

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub extern "C" fn hook_added(x: i32) -> i32 {
    x
}

// (A program does not get these two if nothing in the crate calls them, which
// rustc's exports from a WebAssembly module do not allow for.)
#[cfg_attr(not(target_family = "wasm"), linkage = "linkonce")]
#[unsafe(no_mangle)]
extern "C" fn hook_kept(x: i32) -> i32 {
    x + 1
}

#[cfg_attr(not(target_family = "wasm"), linkage = "linkonce_odr")]
#[unsafe(no_mangle)]
extern "C" fn merged() -> i32 {
    6
}

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub static HOOK_LIMITS: [i32; 2] = [7, 8];

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub static HOOK_SIZES: [i32; 2] = [1, 2];

#[linkage = "weak"]
#[unsafe(no_mangle)]
pub static mut hook_calls: i32 = 0;

/// Both calls are made: the body above may not be the one.
pub fn sum() -> i32 {
    hook_added(1) + hook_added(1)
}

pub fn own() -> i32 {
    hook_kept(1) * 10 + merged()
}

#[inline]
pub fn inlined() -> i32 {
    hook_added(5)
}

pub fn limits() -> [i32; 2] {
    unsafe { (&raw const HOOK_LIMITS).read_volatile() }
}

pub fn sizes() -> [i32; 2] {
    unsafe { (&raw const HOOK_SIZES).read_volatile() }
}
