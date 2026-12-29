//! A pointer in a constant's value is checked with its metadata: a box as an
//! exclusive reference, an object pointer by its vtable's trait.
#![allow(dead_code, invalid_reference_casting, static_mut_refs)]
use std::fmt::Debug;
use std::mem::{align_of_val, forget, size_of_val, transmute};
use std::ptr::{self, NonNull};

static WORDS: [u16; 2] = [3, 4];

trait Base {
    fn base(&self) -> u8 {
        1
    }
}
trait Derived: Base {}
impl Base for u8 {}
impl Derived for u8 {}

/// A box of a type without bytes needs only an aligned address.
const EMPTY: Box<[u16; 0]> = unsafe { transmute(NonNull::<[u16; 0]>::dangling()) };
const NO_BOX: Option<Box<bool>> = None;

/// The memory of a mutable static is the program's to change.
static mut BYTES: [u8; 2] = [5, 6];
static mut CHANGED: Box<[u8]> = unsafe { transmute(&raw mut BYTES as *mut [u8]) };

/// As many elements as an address space has bytes, of no bytes each.
const UNITS: &[()] =
    unsafe { std::slice::from_raw_parts(NonNull::dangling().as_ptr(), usize::MAX) };

/// A raw slice promises nothing.
const LONG: *const [u16] = ptr::slice_from_raw_parts(WORDS.as_ptr(), usize::MAX);

/// A vtable says nothing about auto traits.
const SENT: &(dyn Debug + Send) = unsafe { transmute(&7u8 as &dyn Debug) };
const RAISED: &dyn Base = &8u8 as &dyn Derived;

/// The end of an object is an address that is not null, and so is one that
/// the object's alignment keeps from zero.
const END: NonNull<u16> = unsafe { transmute(WORDS.as_ptr().wrapping_add(2)) };
const ODD: NonNull<u8> = unsafe { transmute(WORDS.as_ptr().cast::<u8>().wrapping_add(7)) };

#[cfg(NOWHERE)]
const WRONG: Box<u8> = unsafe { transmute(8usize) };

#[cfg(UNALIGNED)]
const WRONG: Box<u16> = unsafe { transmute(WORDS.as_ptr().cast::<u8>().wrapping_add(1)) };

#[cfg(BOXED)]
const WRONG: Box<u8> = unsafe { transmute(&3u8) };

#[cfg(BOUNDS)]
const WRONG: Box<[u16]> = unsafe { transmute((&WORDS, 3usize)) };

#[cfg(READ_ONLY)]
const WRONG: &mut u8 = unsafe { &mut *(&raw const *&3u8).cast_mut() };

/// What another static holds is not this one's memory.
#[cfg(LENT)]
static mut WRONG: &mut u16 = unsafe { &mut *(&raw const WORDS[1]).cast_mut() };

#[cfg(TOO_LONG)]
const WRONG: &[u16] = unsafe { transmute((&WORDS, usize::MAX)) };

#[cfg(TOO_MANY_BYTES)]
const WRONG: &[u8] = unsafe { transmute((&WORDS, usize::MAX)) };

#[cfg(LENGTH)]
const WRONG: *const [u16] = unsafe { transmute((&WORDS, &WORDS)) };

#[cfg(NO_TABLE)]
const WRONG: *const dyn Debug = unsafe { transmute((&WORDS, 0usize)) };

#[cfg(OTHER_TABLE)]
const WRONG: &dyn Debug = unsafe { transmute(&7u8 as &dyn std::fmt::Display) };

#[cfg(UPCAST)]
const WRONG: u8 = {
    let derived: &dyn Derived = unsafe { transmute(&7u8 as &dyn Base) };
    let _base: &dyn Base = derived;
    1
};

#[cfg(SIZE)]
const WRONG: usize = size_of_val::<dyn Debug>(unsafe { transmute(&7u8 as &dyn std::fmt::Display) });

#[cfg(MAYBE_NULL)]
const WRONG: NonNull<u8> = unsafe { transmute(WORDS.as_ptr().cast::<u8>().wrapping_add(8)) };

#[cfg(NICHE)]
const WRONG: bool = {
    let pointer = WORDS.as_ptr().cast::<u8>().wrapping_add(8);
    let option: Option<NonNull<u8>> = unsafe { transmute(pointer) };
    option.is_some()
};

#[cfg(FUNCTION)]
const WRONG: fn() = unsafe { transmute((main as fn() as *const u8).wrapping_add(4)) };

fn main() {
    let changed = unsafe { &mut *&raw mut CHANGED };
    changed[1] += 1;
    println!(
        "{EMPTY:?} {NO_BOX:?} {changed:?} {} {}",
        UNITS.len() == usize::MAX,
        LONG.is_null()
    );
    forget(EMPTY);
    println!(
        "{SENT:?} {} {}",
        RAISED.base(),
        align_of_val(SENT) + size_of_val(RAISED)
    );
    println!("{}", (END.as_ptr() as usize + 3) - ODD.as_ptr() as usize);
}
