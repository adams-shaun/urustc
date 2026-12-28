//! A crate over two C libraries. An archive with this crate's code takes in
//! the first one, and leaves out the second.
#[link(name = "inside", kind = "static")]
unsafe extern "C" {
    safe fn inside_twice(n: i32) -> i32;
}

#[link(name = "beside", kind = "static", modifiers = "-bundle")]
unsafe extern "C" {
    safe fn beside_square(n: i32) -> i32;
}

pub fn both(n: i32) -> i32 {
    inside_twice(n) + beside_square(n)
}
