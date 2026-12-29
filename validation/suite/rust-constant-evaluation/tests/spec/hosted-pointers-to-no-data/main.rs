//! A function, a vtable and a `TypeId`'s word have addresses in a constant
//! but no bytes that it could read.
#![allow(dead_code)]

use std::any::TypeId;
use std::mem::transmute;

trait Shape {
    fn sides(&self) -> usize;
}

struct Square;

impl Shape for Square {
    fn sides(&self) -> usize {
        4
    }
}

fn five() -> usize {
    5
}

const SHAPE: &dyn Shape = &Square;
const PARTS: (*const (), *const usize) = unsafe { transmute(SHAPE) };

/// References to values without bytes read nothing.
const CODE_UNIT: &() = unsafe { transmute(five as fn() -> usize) };
const TABLE_UNIT: (&(), &[usize; 0]) = unsafe { transmute(SHAPE) };
/// An address may leave where it points to.
const FAR: *const usize = PARTS.1.wrapping_add(3);

const IDS: [TypeId; 3] = [
    TypeId::of::<u8>(),
    TypeId::of::<str>(),
    TypeId::of::<[u8]>(),
];
static NAMED: Option<TypeId> = Some(TypeId::of::<Square>());
/// A `TypeId` moves as the pointers it is made of.
const WORDS: [*const (); 16 / size_of::<usize>()] = unsafe { transmute(IDS[1]) };
const AGAIN: TypeId = unsafe { transmute(WORDS) };

#[cfg(CODE)]
const A: &u8 = unsafe { transmute(five as fn() -> usize) };
#[cfg(TABLE)]
const B: (&(), &usize) = unsafe { transmute(SHAPE) };
#[cfg(STEP)]
const C: *const usize = unsafe { PARTS.1.add(1) };
#[cfg(PAST)]
const D: *const u8 = unsafe { (five as fn() -> usize as *const u8).add(1) };
#[cfg(READ)]
const E: u8 = unsafe { *(five as fn() -> usize as *const u8) };
#[cfg(READ_TABLE)]
const F: usize = unsafe { *PARTS.1 };
#[cfg(WRITE)]
const G: () = unsafe { *(five as fn() -> usize as *mut u8) = 1 };
#[cfg(UNALIGNED)]
const H: &[u32; 0] = unsafe { transmute(five as fn() -> usize) };
#[cfg(ID_BYTE)]
const I: u8 = {
    let id = IDS[0];
    unsafe { (&raw const id).cast::<u8>().read() }
};
#[cfg(ID_NUMBER)]
const J: u128 = unsafe { transmute(IDS[0]) };
#[cfg(ID_REFERENCE)]
const K: [&(); 16 / size_of::<usize>()] = unsafe { transmute(IDS[0]) };
#[cfg(ID_NONNULL)]
const L: std::ptr::NonNull<()> = unsafe { transmute(WORDS[0]) };
#[cfg(ID_LENGTH)]
struct M([u8; unsafe { transmute::<TypeId, [u8; 16]>(TypeId::of::<u8>())[0] as usize }]);

fn main() {
    let code: fn() -> usize = five;
    println!(
        "{} {}",
        std::ptr::eq(CODE_UNIT, code as *const ()),
        SHAPE.sides()
    );
    println!("{}", std::ptr::eq(TABLE_UNIT.1, PARTS.1.cast()));
    println!(
        "{}",
        FAR as usize - PARTS.1 as usize == 3 * size_of::<usize>()
    );
    println!("{} {}", IDS[0] == TypeId::of::<u8>(), IDS[1] == IDS[2]);
    println!(
        "{} {}",
        NAMED == Some(TypeId::of::<Square>()),
        AGAIN == IDS[1]
    );
    // The program has the numbers.
    let words: [usize; 16 / size_of::<usize>()] = unsafe { transmute(TypeId::of::<str>()) };
    println!("{}", WORDS.map(|word| word.addr()) == words);
}
