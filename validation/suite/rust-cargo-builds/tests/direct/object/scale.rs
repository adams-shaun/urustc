//! `--emit=obj` gives this file's own code, for whatever links it.
#![no_std]

/// Never panics, so that a C program has all that the object names.
#[unsafe(no_mangle)]
pub extern "C" fn scale(value: u32, by: u32) -> u32 {
    value.wrapping_mul(by).rotate_left(1)
}
