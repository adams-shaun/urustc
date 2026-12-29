//! A pointer's bytes copied one by one are a pointer again where they stand
//! together in their order. No constant may hold some of them only.
#![allow(dead_code)]

use std::mem::{MaybeUninit, transmute};

type Half = MaybeUninit<[u8; size_of::<usize>() / 2]>;
type Quarter = MaybeUninit<[u8; size_of::<usize>() / 4]>;

#[repr(C)]
struct Split {
    before: usize,
    low: Half,
    high: Half,
}

static NUMBERS: [i32; 2] = [7, 8];

const fn halves(of: &'static i32) -> [Half; 2] {
    unsafe { transmute(of) }
}

static SPLIT: Split = {
    let [low, high] = halves(&NUMBERS[1]);
    Split {
        before: 1,
        low,
        high,
    }
};
const WHOLE: &i32 = {
    let [low, high] = halves(&NUMBERS[0]);
    unsafe { transmute((low, high)) }
};
static QUARTERS: ([Quarter; 1], [Quarter; 3]) = {
    let [a, b, c, d]: [Quarter; 4] = unsafe { transmute(&NUMBERS[1]) };
    ([a], [b, c, d])
};

struct Length(
    [u8; {
        let [low, high] = halves(&5);
        let whole: &i32 = unsafe { transmute([low, high]) };
        *whole as usize
    }],
);

#[cfg(SWAPPED)]
static A: [Half; 2] = {
    let [low, high] = halves(&NUMBERS[0]);
    [high, low]
};
#[cfg(HALF)]
static B: Half = halves(&NUMBERS[0])[0];
#[cfg(MIXED)]
static C: [Half; 2] = [halves(&NUMBERS[0])[0], halves(&NUMBERS[1])[1]];
#[cfg(TWO)]
static D: [Half; 3] = {
    let [low, high] = halves(&NUMBERS[0]);
    [low, high, low]
};
#[cfg(LENGTH)]
struct Bad(
    [u8; {
        let [low, high] = halves(&5);
        let whole: &i32 = unsafe { transmute([high, low]) };
        *whole as usize
    }],
);

fn main() {
    let split: &i32 = unsafe { transmute([SPLIT.low, SPLIT.high]) };
    let quarters: &i32 = unsafe { transmute(QUARTERS) };
    println!("{} {split} {WHOLE} {quarters}", SPLIT.before);
    println!("{}", size_of::<Length>());
}
