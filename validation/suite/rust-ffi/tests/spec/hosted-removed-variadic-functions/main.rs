#![cfg_attr(not(any(denied, item_level)), allow(varargs_without_pattern))]
//! The `...` of a function with a body takes a pattern, even where the
//! function is configured out and the unstable syntax is no matter. The
//! parser says so, at the levels of the crate.

unsafe extern "C" {
    fn strlen(text: *const core::ffi::c_char) -> usize;

    #[cfg(any())]
    fn printf(format: *const core::ffi::c_char, ...) -> core::ffi::c_int;
}

pub type Printer = unsafe extern "C" fn(*const core::ffi::c_char, ...) -> core::ffi::c_int;

pub struct Log;

impl Log {
    #[cfg(any())]
    unsafe extern "C" fn named(level: u8, _: ...) {}

    #[cfg(any())]
    #[cfg_attr(item_level, allow(varargs_without_pattern))]
    unsafe extern "C" fn unnamed(level: u8, ...) {}
}

fn main() {
    println!("{}", unsafe { strlen(c"four".as_ptr()) });
}
