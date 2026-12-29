//! No value has a type without values, so a copy of one is an error, whatever
//! the constant does with it.
#![allow(dead_code)]

use std::mem::MaybeUninit;

#[derive(Clone, Copy)]
enum Never {}

#[derive(Clone, Copy)]
union Slot {
    none: (),
    never: Never,
    pair: (u8, Never),
    many: [Never; 2],
    no_elements: [Never; 0],
    result: Result<u8, Never>,
}

static EMPTY: Slot = Slot { none: () };

/// The place may be named, and storage for it copied.
const NAMED: *const Never = &raw const EMPTY.never;
const STORAGE: [MaybeUninit<Never>; 2] = [MaybeUninit::uninit(); 2];
const NO_ELEMENTS: usize = unsafe { EMPTY.no_elements }.len();
const FINE: Result<u8, Never> = unsafe { Slot { result: Ok(3) }.result };

const fn discard(_: Never) {}

#[cfg(UNION)]
const A: () = {
    let _never = unsafe { EMPTY.never };
};
#[cfg(UNUSED)]
const B: Option<Never> = {
    let some = unsafe { Some(EMPTY.never) };
    std::mem::forget(some);
    None
};
#[cfg(THROUGH_POINTER)]
const C: () = {
    let _never = unsafe { *STORAGE[0].as_ptr() };
};
#[cfg(ARGUMENT)]
const D: () = discard(unsafe { EMPTY.never });
#[cfg(PART)]
const E: () = {
    let _pair = unsafe { EMPTY.pair };
};
#[cfg(ELEMENTS)]
const F: () = {
    let _many = unsafe { EMPTY.many };
};
#[cfg(LENGTH)]
struct G(
    [u8; {
        let _never = unsafe { EMPTY.never };
        1
    }],
);

fn main() {
    let Ok(three) = FINE;
    println!(
        "{three} {NO_ELEMENTS} {} {}",
        STORAGE.len(),
        NAMED.is_null()
    );
}
