//! An element that is taken unchecked must still be in its slice in a constant.
#![feature(abort_immediate, const_index, const_trait_impl)]
#![allow(dead_code)]

const CHANGED: [u8; 3] = {
    let mut bytes = [1, 2, 3];
    unsafe {
        *bytes.get_unchecked_mut(2) += 4;
        *bytes.get_unchecked_mut(0) = *bytes.get_unchecked(1);
    }
    bytes
};

const fn below(limit: u8, number: u8) -> u8 {
    if number >= limit {
        core::process::crash()
    }
    number
}

const KEPT: u8 = below(4, 3);

#[cfg(PAST)]
const WRONG: u8 = {
    let mut bytes = [1, 2, 3];
    unsafe { *bytes.get_unchecked_mut(3) }
};

#[cfg(PAST_RANGE)]
const WRONG: usize = unsafe { [1u8, 2, 3].get_unchecked(2..4).len() };

/// A constant cannot end the program.
#[cfg(ENDED)]
const WRONG: u8 = below(4, 5);

fn main() {
    println!("{CHANGED:?} {KEPT}");
}
