//! A slice made in a constant from a raw pointer to a local, a field or an
//! element, whose storage has the type that the pointer names.
use std::slice;

#[allow(dead_code)]
union Either {
    empty: (),
    byte: u8,
}

const ONE: u8 = {
    let x = 5u8;
    unsafe { slice::from_raw_parts(&raw const x, 1)[0] }
};
const FIELD: u16 = {
    let pair = (7u16, 9u16);
    unsafe { slice::from_raw_parts(&raw const pair.1, 1)[0] }
};
const ELEMENTS: u32 = {
    let array = [3u32, 4];
    let s = unsafe { slice::from_raw_parts(&raw const array as *const u32, 2) };
    s[0] * 10 + s[1]
};
const TEXT: usize = {
    let x = b'q';
    let s = unsafe { slice::from_raw_parts(&raw const x, 1) };
    unsafe { std::str::from_utf8_unchecked(s).len() }
};
const WRITTEN: u8 = {
    let mut x = 5u8;
    unsafe { slice::from_raw_parts_mut(&raw mut x, 1)[0] = 6 };
    x
};
const UNION: u8 = {
    #[cfg(not(uninitialized))]
    let x = Either { byte: 8 };
    #[cfg(uninitialized)]
    let x = Either { empty: () };
    unsafe { slice::from_raw_parts(&raw const x.byte, 1)[0] }
};

fn main() {
    println!("{ONE} {FIELD} {ELEMENTS} {TEXT} {WRITTEN} {UNION}");
}
