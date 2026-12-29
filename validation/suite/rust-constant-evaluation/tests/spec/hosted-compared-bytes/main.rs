//! A constant can compare memory by its bytes, which must all be numbers.
#![feature(const_cmp, core_intrinsics, variant_count)]
#![allow(dead_code, internal_features)]

use std::intrinsics::{compare_bytes, raw_eq};
use std::mem::variant_count;

static SEVENS: [u8; 40] = [7; 40];
const OTHER: [u8; 40] = {
    let mut bytes = [7; 40];
    bytes[37] = 200;
    bytes[38] = 1;
    bytes
};

const fn compare(a: &[u8], b: &[u8], count: usize) -> i32 {
    unsafe { compare_bytes(a.as_ptr(), b.as_ptr(), count) }
}

/// The first byte that differs decides, as an unsigned number.
const ORDERS: [i32; 5] = [
    compare(&SEVENS, &OTHER, 40),
    compare(&OTHER, &SEVENS, 38),
    compare(&SEVENS, &OTHER, 37),
    compare(&[1, 0], &[0, 9], 2),
    unsafe { compare_bytes(1 as *const u8, 2 as *const u8, 0) },
];
const EQUAL: (bool, bool, bool) = unsafe {
    let pair = (3u32, [1u16, 2]);
    (
        raw_eq(&pair, &(3, [1, 2])),
        raw_eq(&pair, &(3, [2, 1])),
        raw_eq(&(), &()),
    )
};
struct Lengths([u8; (compare(&[2], &[1], 1) + 3) as usize]);

/// The number of variants of an instance is a constant of a pattern too.
struct Count<T>(T);
impl<T> Count<T> {
    const VARIANTS: usize = variant_count::<T>();
}
fn is_two<T>(count: usize) -> bool {
    matches!(count, Count::<Option<u8>>::VARIANTS)
}

#[cfg(PADDING)]
const A: bool = unsafe { raw_eq(&(1u8, 2u32), &(1u8, 2u32)) };
#[cfg(UNWRITTEN)]
const B: i32 = unsafe { compare_bytes(std::mem::MaybeUninit::uninit().as_ptr(), &1, 1) };
#[cfg(ADDRESS)]
const C: bool = unsafe { raw_eq(&&1u8, &&2u8) };
#[cfg(PAST_END)]
const D: i32 = compare(&[1, 2, 3], &[1, 2, 3, 4], 4);
#[cfg(NOWHERE)]
const E: i32 = unsafe { compare_bytes(1 as *const u8, &1, 1) };
#[cfg(UNALIGNED)]
const F: bool = {
    let words = [1u32, 2];
    unsafe {
        raw_eq(
            (&raw const words)
                .byte_add(1)
                .cast::<u32>()
                .as_ref_unchecked(),
            &1,
        )
    }
};
#[cfg(CODE)]
const G: i32 = unsafe { compare_bytes(main as *const u8, &1, 1) };
#[cfg(LENGTH)]
struct H([u8; compare(&[1], &[1], 2) as usize]);

fn main() {
    println!("{ORDERS:?} {EQUAL:?} {}", size_of::<Lengths>());
    println!("{} {}", is_two::<u8>(2), is_two::<u8>(1));
}
