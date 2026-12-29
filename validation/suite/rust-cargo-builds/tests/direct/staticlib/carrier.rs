//! Its own library calls a function that only the crate `carried` has.
#[link(name = "above", kind = "static")]
unsafe extern "C" {
    safe fn above_twice(n: i32) -> i32;
}

fn main() {
    println!("{} {}", carried::twice(4), above_twice(4));
    println!("{}", carried::objects());
}
