//! An enum with a `repr` keeps its tag even when it has one variant, and a
//! tag must be a variant's wherever it is read.
#![allow(dead_code)]
use std::mem::transmute;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
enum Only {
    One = 7,
}

#[repr(u8)]
#[derive(Clone, Copy)]
enum Several {
    First = 7,
    Second = 8,
}

#[repr(u8)]
#[derive(Clone, Copy)]
enum Fields {
    One(u8, u8) = 5,
}

enum Never {}

#[repr(u8)]
enum Mixed {
    First,
    Second(Never),
    Third,
}

/// The tag is a byte of the value like any other.
const BYTE: u8 = unsafe { transmute(Only::One) };
const BYTES: [u8; 2] = unsafe { transmute([Only::One; 2]) };
const THREE: [u8; 3] = unsafe { transmute(Fields::One(6, 7)) };

const MADE: Fields = unsafe { transmute([5u8, 8, 9]) };
const NONE: Option<Only> = None;
const THIRD: u8 = {
    let mixed: Mixed = unsafe { transmute(2u8) };
    match mixed {
        Mixed::First => 1,
        _ => 3,
    }
};

#[cfg(ONLY)]
const WRONG: Only = unsafe { transmute(2u8) };

#[cfg(OPTION)]
const WRONG: Option<Only> = unsafe { transmute(2u8) };

#[cfg(ELEMENT)]
const WRONG: &[Only] = unsafe { transmute::<&[u8], &[Only]>(&[7, 8]) };

#[cfg(REFERENT)]
const WRONG: &Only = unsafe { &*(&raw const *&9u8).cast::<Only>() };

#[cfg(CAST)]
const WRONG: usize = {
    let only: Only = unsafe { transmute(2u8) };
    only as usize
};

#[cfg(IDENTITY)]
const WRONG: usize = {
    let only: Only = unsafe { transmute(2u8) };
    std::mem::discriminant(&only);
    1
};

/// The wildcard stands for the other variants, not for other tags.
#[cfg(WILDCARD)]
const WRONG: u8 = {
    let several: Several = unsafe { transmute(2u8) };
    match several {
        Several::First => 1,
        _ => 2,
    }
};

/// A variant that no value has.
#[cfg(EMPTY)]
const WRONG: u8 = {
    let mixed: Mixed = unsafe { transmute(1u8) };
    match mixed {
        Mixed::First => 1,
        _ => 2,
    }
};

#[cfg(STATIC)]
static WRONG: Only = unsafe { transmute(2u8) };

fn main() {
    let Fields::One(first, second) = MADE;
    println!(
        "{BYTE} {BYTES:?} {THREE:?} {first} {second} {THIRD} {}",
        NONE.is_none()
    );
}
