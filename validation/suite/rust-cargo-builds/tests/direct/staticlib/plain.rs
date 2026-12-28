//! A static library without the standard library. The program that it is
//! linked with has to supply `plain_failed`.
#![no_std]

use core::panic::PanicInfo;

unsafe extern "C" {
    safe fn plain_failed(line: u32) -> !;
}

#[panic_handler]
fn failed(info: &PanicInfo<'_>) -> ! {
    plain_failed(info.location().map_or(0, |location| location.line()))
}

/// The largest of `count` numbers.
///
/// # Safety
/// `numbers` points to `count` numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plain_largest(numbers: *const u16, count: usize) -> u16 {
    let numbers = unsafe { core::slice::from_raw_parts(numbers, count) };
    *numbers.iter().max().expect("there is one")
}
