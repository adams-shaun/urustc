//! Operations that overflow or panic each time they run are errors, unless
//! a lint level says otherwise. Each `expect` here must find one, and no
//! other operation may be reported: the program must run.

#![deny(unfulfilled_lint_expectations)]
#![allow(unused_variables, unused_assignments, unreachable_code)]

use std::hint::black_box;

const TOP: u8 = u8::MAX - 1;

struct Limits;

impl Limits {
    const LOW: i8 = i8::MIN;
}

fn constants() {
    #[expect(arithmetic_overflow)]
    let above = || TOP + 2;
    #[expect(arithmetic_overflow)]
    let below = || -Limits::LOW;
    let at = TOP + 1;
    println!("{at} {}", Limits::LOW + 1);
}

/// A local is known by the one value it gets, also through a tuple, a
/// struct or a pattern.
#[expect(unconditional_panic)]
fn once(run: bool) {
    struct Pair {
        left: u32,
        right: u32,
    }
    if run {
        let (left, right) = (4, 4);
        let pair = Pair { left, right };
        println!("{}", 1 / (pair.left - pair.right));
    }
}

/// After a second assignment, it is known until the block ends.
fn again() {
    let mut count = 250_u8;
    count = 251;
    println!("{}", count + 4);
    // (The call above ended the block.)
    let wrapped = std::panic::catch_unwind(|| ());
    count = black_box(count);
    println!("{} {}", count, wrapped.is_ok());
}

/// What a reference may change is not known.
fn borrowed() {
    let mut divisor = 0;
    let place = &mut divisor;
    *place = 5;
    println!("{}", 10 / divisor);
}

/// Of a known condition, only the side it takes counts.
fn sides() {
    const WIDTH: u32 = 8;
    let high = if WIDTH > 32 {
        1_u32 << (WIDTH + 32)
    } else {
        1_u32 << (WIDTH + 23)
    };
    let shift = match WIDTH {
        8 => 7,
        _ => 1 / (WIDTH - WIDTH),
    };
    println!("{high} {}", 1_u8 << shift);
}

/// Where paths meet, a local has no one value.
fn meeting(first: bool) {
    let divisor = if first { 0 } else { 2 };
    if !first {
        println!("{}", 9 / divisor);
    }
}

fn lengths(run: bool, words: [u16; 4], at: usize) {
    if run {
        #[expect(unconditional_panic)]
        let past = words[4];
        #[expect(unconditional_panic)]
        let inner = [words, words][at][7];
    }
    // The length of a slice is not known.
    let slice: &[u16] = &words;
    println!("{} {:?}", words[3], slice.get(at));
}

fn shifts(run: bool, value: u16) {
    if run {
        #[expect(arithmetic_overflow)]
        let left = value << 16;
        #[expect(arithmetic_overflow)]
        let right = value >> -1;
    }
    println!("{}", value >> 15);
}

macro_rules! less {
    ($left:expr, $right:expr) => {
        $left - $right
    };
}

fn macros(run: bool) {
    if run {
        #[expect(arithmetic_overflow)]
        let negative = less!(1_u8, 2);
    }
    println!("{}", less!(2_u8, 1));
}

#[cfg(overflow)]
fn rejected() -> i32 {
    let large = i32::MAX;
    large + 1
}

#[cfg(division)]
fn rejected() -> i32 {
    let (total, count) = (10, 0);
    total % count
}

#[cfg(index)]
fn rejected() -> i32 {
    let days = [31, 28, 31];
    let month = 3;
    days[month]
}

#[cfg(not(any(overflow, division, index)))]
fn rejected() -> i32 {
    0
}

fn main() {
    constants();
    once(false);
    again();
    borrowed();
    sides();
    meeting(false);
    lengths(false, [1, 2, 3, 4], 1);
    shifts(false, 0x8000);
    macros(false);
    println!("{}", rejected());
}
