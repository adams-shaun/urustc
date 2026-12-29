//! A `ManuallyDrop` may outlive what it refers to, so the references in one
//! may lead nowhere. They are still references, neither null nor unaligned.
#![allow(dead_code)]

use std::mem::{ManuallyDrop, transmute};

const NOWHERE: ManuallyDrop<&u8> = unsafe { transmute(5usize) };
const FREED: ManuallyDrop<Box<u32>> = unsafe { transmute(8usize) };
const SOME: ManuallyDrop<(u8, Option<&u16>, [&u8; 2])> =
    ManuallyDrop::new((1, Some(&2), unsafe { transmute([3usize, 4]) }));
const NO_ONE: ManuallyDrop<Option<&u8>> = unsafe { transmute(0usize) };
const LONG: ManuallyDrop<&[u8]> = unsafe { transmute([1usize, 500]) };
/// Nor is the value that one leads to looked at.
const NO_BOOL: ManuallyDrop<&bool> = unsafe { transmute(&7u8) };
const NO_TEXT: ManuallyDrop<&str> = unsafe { transmute(&[255u8, 254] as &[u8]) };
static SHARED: ManuallyDrop<&u8> = unsafe { transmute(9usize) };

struct Length(
    [u8; {
        let _gone: ManuallyDrop<&u8> = unsafe { transmute(5usize) };
        3
    }],
);

#[cfg(NULL)]
const A: ManuallyDrop<&u8> = unsafe { transmute(0usize) };
#[cfg(UNALIGNED)]
const B: ManuallyDrop<&u32> = unsafe { transmute(6usize) };
#[cfg(TOO_LONG)]
const C: ManuallyDrop<&[u8]> = unsafe { transmute([1usize, usize::MAX]) };
#[cfg(EMPTY)]
const D: ManuallyDrop<&std::convert::Infallible> = unsafe { transmute(&5u8) };
#[cfg(VALUE)]
const E: ManuallyDrop<std::num::NonZero<u8>> = unsafe { transmute(0u8) };
#[cfg(TABLE)]
const F: ManuallyDrop<&dyn Send> = unsafe { transmute([1usize, 8]) };
#[cfg(BESIDE)]
const G: (ManuallyDrop<&u8>, &u8) = unsafe { transmute([5usize, 5]) };
#[cfg(BEHIND)]
const H: &&u8 = unsafe { transmute::<&ManuallyDrop<&u8>, _>(&NOWHERE) };
#[cfg(LOCAL)]
const I: ManuallyDrop<&u8> = unsafe {
    let gone = 5;
    transmute(&gone)
};
#[cfg(TARGET_VALUE)]
const J: ManuallyDrop<bool> = unsafe { transmute(7u8) };

fn main() {
    println!("{} {}", LONG.len(), NO_TEXT.len());
    println!("{} {} {}", SOME.0, SOME.1.is_some(), NO_ONE.is_some());
    println!("{}", size_of::<Length>());
}
