//! `r#` is how an identifier is written, not a part of the name: an `extern
//! crate` item finds the same library with it, and binds the same name.

extern crate r#alloc;
extern crate r#core as r#match;
#[macro_use]
extern crate r#helper;

use r#helper::r#double as twice;

fn main() {
    let list = alloc::vec![1u32, 2, 3];
    println!("{}", list.len());
    println!("{}", r#match::cmp::max(4, 2));
    println!("{} {}", helper::double(4), twice(5));
    println!("{}", seven!());
}
