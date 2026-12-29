//! A crate asks for the stack that its functions need, whatever program they
//! are in. It hands the linker that makes the module an argument.

#![feature(link_arg_attribute)]

use attic::rummage;

#[cfg(unknown)]
#[link(name = "--dust", kind = "link-arg")]
unsafe extern "C" {}

fn main() {
    println!("{}", rummage(4000));
}
