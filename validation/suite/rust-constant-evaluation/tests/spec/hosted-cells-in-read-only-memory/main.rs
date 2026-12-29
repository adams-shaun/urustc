//! A constant may not hold a reference to a cell in read-only memory.
//! Whether there is a cell depends on the value: `None` has none.
#![allow(dead_code)]

use std::cell::{Cell, UnsafeCell};
use std::mem::{ManuallyDrop, transmute};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

struct Shared<T: 'static>(&'static T);
unsafe impl<T> Sync for Shared<T> {}

union Either {
    number: u8,
    cell: ManuallyDrop<UnsafeCell<u8>>,
}

static COUNTER: AtomicU32 = AtomicU32::new(1);
static NUMBER: u32 = 7;

const SIGNED: &AtomicI32 = unsafe { transmute(&COUNTER) };
const NOTHING: &Option<Cell<u8>> = unsafe { transmute(&[0u8, 0]) };
static EMPTY: Shared<Cell<[u8; 0]>> = Shared(unsafe { transmute(&7u8) });
// No element, no cell.
const ROW: &Cell<[u8]> = unsafe { transmute::<&[u8], _>(&[]) };
const WORDS: &mut UnsafeCell<[u32]> = UnsafeCell::from_mut(&mut []);
const POINTER: *const Cell<u8> = unsafe { transmute(&7u8) };

#[cfg(SHARED)]
const BAD: &Cell<u8> = unsafe { transmute(&7u8) };
#[cfg(FIELD)]
const BAD: &(u8, Cell<u8>) = unsafe { transmute(&[7u8, 8]) };
#[cfg(ELEMENT)]
const BAD: &[Option<Cell<u8>>] = unsafe { transmute(&[[0u8, 0], [1, 5]] as &[[u8; 2]]) };
#[cfg(VARIANT)]
const BAD: &Option<Cell<u8>> = unsafe { transmute(&[1u8, 5]) };
#[cfg(UNION)]
static BAD: Shared<Either> = Shared(unsafe { transmute(&7u8) });
#[cfg(SLICE)]
const BAD: &Cell<[u8]> = unsafe { transmute::<&[u8], _>(&[7]) };
#[cfg(STATIC)]
const BAD: &AtomicU32 = unsafe { transmute(&NUMBER) };

fn main() {
    SIGNED.store(-5, Ordering::Relaxed);
    println!("{}", COUNTER.load(Ordering::Relaxed) as i32);
    println!("{} {}", NOTHING.is_none(), EMPTY.0.get().len());
    println!("{} {NUMBER}", POINTER.is_null());
    println!(
        "{} {}",
        ROW.as_slice_of_cells().len(),
        WORDS.get_mut().len()
    );
}
