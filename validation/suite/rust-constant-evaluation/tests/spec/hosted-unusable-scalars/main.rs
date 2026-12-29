//! Bytes that are no number may be made into one, but not read as one.
#![allow(dead_code, unused_variables)]
use std::mem::{MaybeUninit, transmute};

static BYTE: u8 = 3;

/// Its address is known only when the program runs.
const fn byte() -> &'static u8 {
    &BYTE
}

const UNREAD: u8 = {
    let address: usize = unsafe { transmute(byte()) };
    let nothing: u32 = unsafe { transmute(MaybeUninit::<u32>::uninit()) };
    let neither: bool = unsafe { transmute(2u8) };
    let both: (usize, u8) = unsafe { transmute((byte(), 5u8)) };
    both.1
};

/// The pointer comes back from the number.
const BACK: &u8 = {
    let words: [usize; 2] = unsafe { transmute([byte(); 2]) };
    unsafe { transmute::<[usize; 2], [&u8; 2]>(words)[1] }
};

struct Meters(usize);

const fn ignore(number: usize) -> u8 {
    1
}

const fn hidden() -> usize {
    unsafe { transmute(byte()) }
}

#[cfg(COMPARED)]
const WRONG: bool = unsafe { transmute::<&u8, usize>(byte()) } == 4;

#[cfg(ADDED)]
const WRONG: usize = unsafe { transmute::<&u8, usize>(byte()) } % 2;

#[cfg(CONVERTED)]
const WRONG: u8 = unsafe { transmute::<MaybeUninit<u32>, u32>(MaybeUninit::uninit()) } as u8;

#[cfg(PASSED)]
const WRONG: u8 = ignore(unsafe { transmute(byte()) });

/// A struct of one number is copied as that number.
#[cfg(WRAPPED)]
const WRONG: u8 = {
    let meters: Meters = unsafe { transmute(byte()) };
    let moved = meters;
    1
};

#[cfg(FIELD)]
const WRONG: u8 = {
    let pair = (unsafe { transmute::<&u8, usize>(byte()) }, 1);
    pair.1
};

#[cfg(RETURNED)]
const WRONG: u8 = {
    let address = hidden();
    1
};

#[cfg(BRANCHED)]
const WRONG: u8 = if unsafe { transmute::<u8, bool>(2) } {
    1
} else {
    2
};

#[cfg(MATCHED)]
const WRONG: u8 = {
    let option: Option<bool> = unsafe { transmute(MaybeUninit::<u8>::uninit()) };
    match option {
        Some(_) => 1,
        None => 2,
    }
};

#[cfg(NICHE)]
const WRONG: bool = {
    let option: Option<&u8> = unsafe { transmute(MaybeUninit::<usize>::uninit()) };
    option.is_some()
};

#[cfg(NULL)]
const WRONG: bool = {
    let pointer: *const u8 = unsafe { transmute(MaybeUninit::<usize>::uninit()) };
    pointer.is_null()
};

fn main() {
    println!("{UNREAD} {BACK}");
}
