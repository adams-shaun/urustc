//! The distance of two pointers into one object is known in a constant,
//! before the object has an address. A value without bytes needs no object:
//! any aligned address but null refers to one.

#![allow(integer_to_ptr_transmutes)]

use std::mem::transmute;
use std::ptr;

#[repr(C)]
struct Row {
    first: u32,
    second: u32,
    third: u32,
}

static ROW: Row = Row {
    first: 1,
    second: 2,
    third: 3,
};
static LIST: [u16; 4] = [1, 2, 3, 4];

/// The position of `what`, found without an index.
const fn position(list: &[u16], what: u16) -> usize {
    let mut at = list.as_ptr();
    unsafe {
        while *at != what {
            at = at.add(1);
        }
        at.offset_from(list.as_ptr()) as usize
    }
}

const FIELDS: isize = unsafe { (&raw const ROW.third).offset_from(&raw const ROW.first) };
const BYTES: isize = unsafe { (&raw const ROW.third).byte_offset_from(&raw const ROW.first) };
const BACK: isize = unsafe { LIST.as_ptr().offset_from(LIST.as_ptr().add(3)) };
const TEXT: usize = {
    let text = "some text";
    unsafe { text.as_ptr().add(5).offset_from_unsigned(text.as_ptr()) }
};
static SAME: bool = unsafe {
    let second = &raw const ROW.second;
    second.offset(1).offset(-1).offset_from(second) == 0
};
const LOCAL: isize = {
    let mut list = [1u16, 2, 3];
    let start = list.as_mut_ptr();
    unsafe {
        start.add(1).write(7);
        start.add(2).offset_from(start) * list[1] as isize
    }
};
/// Two equal addresses are of no object.
const ADDRESS: isize = {
    let address = ptr::without_provenance::<u32>(64);
    unsafe { address.offset_from(address) }
};

/// A type depends on one.
const FOUND: usize = position(&LIST, 3);
static FILLED: [u8; FOUND] = [9; FOUND];

const EMPTY: &[u32; 0] = unsafe { transmute(4usize) };
const UNIT: &() = unsafe { transmute(1usize) };
const READ: () = *UNIT;

#[cfg(apart)]
const BAD: isize = unsafe { (&raw const ROW.first).offset_from(LIST.as_ptr().cast()) };
#[cfg(before)]
const BAD: usize = unsafe { LIST.as_ptr().offset_from_unsigned(LIST.as_ptr().add(1)) };
#[cfg(uneven)]
const BAD: isize = unsafe {
    let list = LIST.as_ptr();
    list.add(1).cast::<u32>().offset_from(list.cast())
};
#[cfg(unaligned)]
const BAD: &[u32; 0] = unsafe { transmute(2usize) };

fn main() {
    println!("{FIELDS} {BYTES} {BACK} {TEXT} {SAME} {LOCAL} {ADDRESS}");
    println!("{FILLED:?} {EMPTY:?} {READ:?} {}", matches!((), READ));
    println!("{}", matches!(Some(&()), Some(UNIT)));
    #[cfg(any(apart, before, uneven, unaligned))]
    println!("{BAD:?}");
}
