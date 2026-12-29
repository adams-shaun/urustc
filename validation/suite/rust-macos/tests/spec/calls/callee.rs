//! The other side of each call, compiled by itself.
use std::ffi::{CStr, VaList, c_char};

/// From the ninth one on, they are on the stack: `i8`, `u16`, `bool`, `i16`, `u8`, `f32` in
/// the first general registers' overflow, one right after another.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub extern "C" fn small(
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    g: u8,
    h: u8,
    i: i8,
    j: u16,
    k: bool,
    l: i16,
    m: u8,
    n: f32,
    o: u64,
) -> [i64; 2] {
    let first = [a, b, c, d, e, f, g, h].map(i64::from).iter().sum();
    let rest = i64::from(i) + i64::from(j) * 10 + i64::from(k) * 1000 + i64::from(l) * 10_000;
    [
        first,
        rest + i64::from(m) * 1_000_000 + (n * 2.0) as i64 + o as i64 * 100_000_000,
    ]
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Pair(pub f32, pub f32);

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Three(pub u8, pub u8, pub u8);

/// More floats than registers: a record of two that finds none left is on the stack.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub extern "C" fn floats(
    a: f32,
    b: f64,
    c: f32,
    d: f64,
    e: f32,
    f: f64,
    g: f32,
    h: f64,
    i: f32,
    j: f64,
    k: i8,
    l: Pair,
    m: u16,
) -> Pair {
    let registers = f64::from(a) + b + f64::from(c) + d + f64::from(e) + f + f64::from(g) + h;
    let stack = f64::from(i) * j + f64::from(k) + f64::from(l.0 * l.1) + f64::from(m);
    Pair(registers as f32, stack as f32)
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub extern "C" fn records(
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    g: u8,
    h: Three,
    i: Three,
    j: u8,
) -> [u32; 2] {
    let first = [a, b, c, d, e, f, g].map(u32::from).iter().sum();
    let bytes = [h.0, h.1, h.2, i.0, i.1, i.2, j];
    [
        first,
        bytes
            .iter()
            .fold(0, |all, &byte| all * 13 + u32::from(byte)),
    ]
}

/// A 128-bit integer keeps its alignment on the stack.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub extern "C" fn wide(
    a: u64,
    b: u64,
    c: u64,
    d: u64,
    e: u64,
    f: u64,
    g: u64,
    h: u64,
    i: u8,
    j: u128,
    k: u8,
) -> u128 {
    u128::from(a + b + c + d + e + f + g + h) + j * u128::from(i) + u128::from(k)
}

/// # Safety
/// `count` numbers and as many others follow as the body reads.
pub unsafe extern "C" fn variadic(count: i32, mut rest: ...) -> f64 {
    let mut copy = rest.clone();
    let mut sum = f64::from(count);
    unsafe {
        sum += f64::from(rest.next_arg::<i32>()) + rest.next_arg::<f64>();
        sum += after(&mut rest);
        // The copy is still at the start.
        sum += f64::from(copy.next_arg::<i32>()) * 1000.0;
    }
    sum
}

unsafe fn after(rest: &mut VaList<'_>) -> f64 {
    unsafe {
        let whole = rest.next_arg::<u64>() as f64 + rest.next_arg::<i64>() as f64;
        let part = rest.next_arg::<f64>();
        whole + part + CStr::from_ptr(rest.next_arg::<*const c_char>()).count_bytes() as f64
    }
}
