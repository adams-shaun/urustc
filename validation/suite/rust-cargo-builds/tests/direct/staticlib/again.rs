//! Two C libraries that call each other: a linker that reads each archive once
//! needs the first one again after the second.

#[link(name = "outer", kind = "static", modifiers = "-bundle")]
unsafe extern "C" {
    safe fn outer(n: i32) -> i32;
}

#[link(name = "inner", kind = "static", modifiers = "-bundle")]
unsafe extern "C" {}

#[link(name = "outer", kind = "static", modifiers = "-bundle")]
unsafe extern "C" {}

#[unsafe(no_mangle)]
pub extern "C" fn again(n: i32) -> i32 {
    outer(n) + 1
}
