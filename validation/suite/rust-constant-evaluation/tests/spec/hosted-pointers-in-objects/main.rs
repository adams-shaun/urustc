//! Two pointers have a distance when all that lies between them is one live
//! object, and a pointer moves within its object.
#![allow(dead_code)]
use std::ptr;

static WORDS: [u16; 4] = [1, 2, 3, 4];

const WITHIN: (isize, isize, usize) = {
    let start = &raw const WORDS[0];
    let end = unsafe { start.add(4) };
    unsafe {
        (
            end.offset_from(start),
            start.offset_from(end),
            end.offset_from_unsigned(start),
        )
    }
};

/// Between a pointer and itself is nothing, wherever it points.
const NOTHING: isize = {
    let outside = (&raw const WORDS[0]).wrapping_add(9);
    let ended = {
        let gone = 3u8;
        &raw const gone
    };
    let address = ptr::without_provenance::<u8>(8);
    unsafe {
        outside.offset_from(outside) + ended.offset_from(ended) + address.offset_from(address)
    }
};

/// A step of no bytes goes nowhere.
const STILL: bool =
    unsafe { ptr::null::<u8>().add(0).is_null() && ptr::null::<()>().add(5).is_null() };

#[cfg(PAST)]
const WRONG: isize = {
    let start = (&raw const WORDS[0]).cast::<u8>();
    unsafe { start.wrapping_add(9).offset_from(start) }
};

#[cfg(BACKWARDS)]
const WRONG: isize = {
    let start = (&raw const WORDS[0]).cast::<u8>();
    unsafe { start.offset_from(start.wrapping_add(9)) }
};

/// More than an `isize` can tell.
#[cfg(TOO_FAR)]
const WRONG: isize = {
    let start = (&raw const WORDS[0]).cast::<u8>();
    unsafe {
        start
            .wrapping_add(isize::MAX as usize + 3)
            .offset_from(start)
    }
};

#[cfg(ADDRESS)]
const WRONG: isize = {
    let address = ptr::without_provenance::<u8>(8);
    unsafe { address.offset_from(ptr::without_provenance(4)) }
};

#[cfg(MOVED_ADDRESS)]
const WRONG: *const u8 = unsafe { ptr::without_provenance::<u8>(8).add(1) };

#[cfg(NULL)]
const WRONG: bool = unsafe { ptr::null::<u8>().add(1).is_null() };

#[cfg(ENDED)]
const WRONG: isize = {
    let ended = {
        let gone = [3u8, 4];
        &raw const gone[0]
    };
    unsafe { ended.wrapping_add(1).offset_from(ended) }
};

#[cfg(MOVED_ENDED)]
const WRONG: u8 = {
    let ended = {
        let gone = [3u8, 4];
        &raw const gone[0]
    };
    let _moved = unsafe { ended.add(1) };
    1
};

fn main() {
    println!("{WITHIN:?} {NOTHING} {STILL}");
}
