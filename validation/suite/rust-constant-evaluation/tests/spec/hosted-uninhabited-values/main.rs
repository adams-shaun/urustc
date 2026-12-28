//! A type without values has no constant, but types that merely mention it
//! do, and a constant function may have a branch that would need a value.
#![allow(dead_code, invalid_value, unreachable_code, unused_variables)]

use std::mem::{MaybeUninit, transmute};

#[derive(Debug)]
enum Void {}

const NOTHING: Option<Void> = None;
const NO_ELEMENTS: [Void; 0] = [];
const ROOM: MaybeUninit<Void> = MaybeUninit::uninit();
const ONLY_OK: Result<u8, Void> = unsafe { transmute(5u8) };
static EMPTY: &[Void] = &[];

const fn choose(impossible: bool) -> u8 {
    if impossible {
        let _made: Void = unsafe { transmute(()) };
        1
    } else {
        2
    }
}
const CHOSEN: u8 = choose(false);

fn main() {
    let Ok(five) = ONLY_OK;
    println!("{NOTHING:?} {NO_ELEMENTS:?} {EMPTY:?} {five} {CHOSEN}");
    println!("{}", size_of_val(&ROOM));
}

#[cfg(constant)]
const MADE: Void = unsafe { transmute(()) };
#[cfg(field)]
const MADE: (u8, Void) = unsafe { transmute(1u8) };
#[cfg(chosen)]
const MADE: u8 = choose(true);
#[cfg(unreachable)]
const MADE: u8 = unsafe { std::hint::unreachable_unchecked() };
#[cfg(statics)]
unsafe extern "C" {
    static MADE: Void;
}
