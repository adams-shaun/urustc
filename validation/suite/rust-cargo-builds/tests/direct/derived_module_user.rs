//! A module that a derive generates also sees the items around the module.
#![cfg_attr(not(denied), allow(proc_macro_derive_resolution_fallback))]
#![allow(dead_code, non_snake_case)]

use derived_module::*;

struct Unit;

// Before the prelude's.
type Result = u8;

const LIMIT: u8 = 21;

fn twice(value: u8) -> u8 {
    value * 2
}

// Attributes of the item say nothing of what is generated.
#[allow(proc_macro_derive_resolution_fallback)]
#[derive(Doubled)]
struct Source;

#[cfg(nested)]
#[derive(Nested)]
struct Outer;

#[cfg(replaced)]
#[replaced]
struct Gone;

fn in_a_block() -> u8 {
    const LIMIT: u8 = 4;
    fn twice(value: u8) -> u8 {
        value + 2
    }
    #[derive(Doubled)]
    struct Inside;
    doubled::give()
}

fn main() {
    let _: doubled::Unit = Unit;
    assert_eq!((doubled::give(), doubled::shadow(), doubled::quiet()), (42, 1, 21));
    assert_eq!(in_a_block(), 6);
}
