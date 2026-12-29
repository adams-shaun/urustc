//! An element of a raw slice is found from the slice's start: the length alone
//! promises nothing, and start and element must lie in one object.
use std::ptr;

const WORDS: [i32; 4] = [1, 2, 3, 4];

/// The first four words of a slice said to have `usize::MAX`.
const SUM: i32 = {
    let words = ptr::slice_from_raw_parts(WORDS.as_ptr(), usize::MAX);
    let (mut at, mut sum) = (0, 0);
    while at < WORDS.len() {
        sum += unsafe { (*words)[at] };
        at += 1;
    }
    sum
};

/// Elements without bytes are all at one address.
const UNITS: usize = {
    let units = ptr::slice_from_raw_parts([(); 2].as_ptr(), usize::MAX);
    unsafe { (*units)[usize::MAX - 1] };
    units.len()
};

struct Pair {
    first: u8,
    second: u8,
}

/// A first field's address is its struct's, wherever that is.
const FIRST: (bool, u8) = {
    let nowhere: *const Pair = ptr::null();
    let pairs = [
        Pair {
            first: 5,
            second: 6,
        },
        Pair {
            first: 7,
            second: 8,
        },
    ];
    let end = pairs.as_ptr().wrapping_add(2);
    let (first, past) = unsafe { (&raw const (*nowhere).first, &raw const (*end).first) };
    let last = unsafe { past.cast::<Pair>().sub(1).read() };
    (first.is_null(), last.first + last.second)
};

#[cfg(PAST)]
const WRONG: i32 = {
    let words = ptr::slice_from_raw_parts(WORDS.as_ptr(), 5);
    unsafe { (*words)[4] }
};

/// Four times the index is 4, if it wraps.
#[cfg(OVERFLOW)]
const WRONG: i32 = {
    let words = ptr::slice_from_raw_parts(WORDS.as_ptr(), usize::MAX);
    unsafe { (*words)[usize::MAX / 4 + 2] }
};

#[cfg(GREATEST)]
const WRONG: i32 = {
    let words = ptr::slice_from_raw_parts(WORDS.as_ptr().wrapping_add(2), usize::MAX);
    unsafe { (*words)[usize::MAX - 1] }
};

#[cfg(WRITTEN)]
const WRONG: i32 = {
    let mut words = WORDS;
    let slice = ptr::slice_from_raw_parts_mut(words.as_mut_ptr(), usize::MAX);
    unsafe { (*slice)[usize::MAX / 4 + 2] = 9 };
    words[1]
};

/// The element exists, but not the slice's start.
#[cfg(BEFORE)]
const WRONG: i32 = {
    let words = ptr::slice_from_raw_parts(WORDS.as_ptr().wrapping_sub(1), 5);
    unsafe { (*words)[1] }
};

#[cfg(FIELD)]
const WRONG: bool = {
    let nowhere: *const (u8, [u8; 2]) = ptr::null();
    unsafe { (&raw const (*nowhere).1[1]).is_null() }
};

#[cfg(LENGTH)]
const WRONG: i32 = {
    #[allow(dead_code)]
    struct Wrong(
        [u8; {
            let words = ptr::slice_from_raw_parts(WORDS.as_ptr(), usize::MAX);
            unsafe { (*words)[usize::MAX / 4 + 2] as usize }
        }],
    );
    1
};

fn main() {
    println!("{SUM} {} {FIRST:?}", UNITS == usize::MAX);
    #[cfg(any(PAST, OVERFLOW, GREATEST, WRITTEN, BEFORE, FIELD, LENGTH))]
    println!("{WRONG}");
}
