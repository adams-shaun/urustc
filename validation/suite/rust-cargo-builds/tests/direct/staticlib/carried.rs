//! A crate that carries its C libraries: who uses it has no need of their
//! files.
#[link(name = "inside", kind = "static")]
unsafe extern "C" {
    safe fn inside_twice(n: i32) -> i32;
}

/// Counted by `libenrol.a`, which has one object that nothing calls for.
#[unsafe(no_mangle)]
static mut enrolled: i32 = 0;

#[link(name = "enrol", kind = "static", modifiers = "+whole-archive")]
unsafe extern "C" {}

pub fn twice(n: i32) -> i32 {
    inside_twice(n)
}

pub fn objects() -> i32 {
    unsafe { enrolled }
}
