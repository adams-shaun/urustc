//! `core::intrinsics` stays the unstable module under any name of its crate.
//! A module of the crate's own is another one.

use std as library;

mod intrinsics {
    pub use std::mem::transmute;

    pub fn copy(from: &[u8], to: &mut [u8]) {
        to.copy_from_slice(from);
    }
}

mod core {
    pub mod intrinsics {
        pub use std::mem::transmute as exchange;
    }
}

#[cfg(renamed)]
unsafe fn refused(n: [u8; 4]) -> u32 {
    unsafe { library::intrinsics::transmute(n) }
}

#[cfg(external)]
extern crate core as base;
#[cfg(external)]
unsafe fn refused(from: *const u8, to: *mut u8) {
    unsafe { base::intrinsics::copy(from, to, 1) }
}

#[cfg(nested)]
mod nested {
    unsafe fn refused(to: *mut u8) {
        unsafe { super::library::intrinsics::write_bytes(to, 0, 1) }
    }
}

#[cfg(imported)]
use library::intrinsics::copy_nonoverlapping;

#[repr(C)]
#[derive(Clone, Copy)]
struct Pair(u16, u16);

fn main() {
    let mut bytes = [0; 2];
    intrinsics::copy(&[3, 4], &mut bytes);
    let pair = Pair(257, 257);
    // SAFETY: a pair is the four bytes of the number, without padding.
    let first: u32 = unsafe { intrinsics::transmute(pair) };
    // SAFETY: as above.
    let second: u32 = unsafe { core::intrinsics::exchange(pair) };
    // SAFETY: as above.
    let third: u32 = unsafe { library::mem::transmute(pair) };
    println!("{bytes:?} {first:x} {second:x} {third:x}");
}
