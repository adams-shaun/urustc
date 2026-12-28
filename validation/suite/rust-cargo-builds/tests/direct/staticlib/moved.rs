//! The command line says where a library of the source is.
#[link(name = "inside")]
unsafe extern "C" {
    safe fn inside_twice(n: i32) -> i32;
}

fn main() {
    println!("{}", inside_twice(21));
}
