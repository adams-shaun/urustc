//! The command line names the C library, as a build script does.
unsafe extern "C" {
    safe fn inside_twice(n: i32) -> i32;
}

pub fn twice(n: i32) -> i32 {
    inside_twice(n)
}
