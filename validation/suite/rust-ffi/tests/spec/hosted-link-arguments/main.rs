//! A crate can hand its linker an argument: here, second names for its
//! functions. Each program that uses the crate is linked with it as well.

#![feature(link_arg_attribute)]

use bell::{ring, strike};

#[cfg(empty)]
#[link(name = "", kind = "link-arg")]
unsafe extern "C" {}

#[cfg(twice)]
#[link(
    name = "--gc-sections",
    kind = "link-arg",
    modifiers = "+verbatim,-verbatim"
)]
unsafe extern "C" {}

// The same argument may come again: a linker can mean each.
#[link(name = "--defsym=noon=bell_strike", kind = "link-arg")]
#[link(name = "--no-gc-sections", kind = "link-arg")]
#[link(name = "--no-gc-sections", kind = "link-arg")]
unsafe extern "C" {
    safe fn noon(times: u32) -> u32;
}

fn main() {
    println!("{} {}", ring(3), strike(3));
    println!("{}", noon(12));
}
