//! A shared library that shows the functions of a static C library, and those
//! that its dependencies name for C.
extern crate idle;

#[link(
    name = "inside",
    kind = "static",
    modifiers = "+export-symbols,+whole-archive"
)]
unsafe extern "C" {
    safe fn inside_twice(n: i32) -> i32;
}

#[unsafe(no_mangle)]
pub extern "C" fn wrapped(n: i32) -> i32 {
    inside_twice(n) + 1
}
