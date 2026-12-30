//! The callees of `main.rs`, compiled on their own: both sides follow the
//! convention or the numbers differ.
#![allow(improper_ctypes_definitions)]
use std::arch::x86_64::{__m128i, _mm_add_epi32};

/// 1, 2, 4 or 8 bytes travel in an integer register, whatever they are.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub left: f32,
    pub right: f32,
}

/// Any other size travels as the address of a copy.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Triple(pub [u8; 3]);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Wide {
    pub first: u64,
    pub second: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Empty;

/// A place decides about a register, so that the second one is `xmm1`.
#[unsafe(no_mangle)]
pub extern "C" fn mixed(a: u8, b: f64, c: Pair, d: f32, e: Triple, f: i16, g: f64, h: Wide) -> f64 {
    let e = e.0.map(f64::from);
    let parts = [
        a.into(),
        b,
        c.left.into(),
        c.right.into(),
        d.into(),
        e[0],
        e[1],
        e[2],
        f.into(),
        g,
        h.first as f64,
        h.second,
    ];
    parts.iter().fold(0.0, |all, part| all * 2.0 + part)
}

/// The caller's copy is the callee's to change.
#[unsafe(no_mangle)]
pub extern "C" fn emptied(mut wide: Wide, pair: Pair) -> Wide {
    wide.first += pair.left as u64;
    wide.second *= f64::from(pair.right);
    let result = wide;
    wide.first = 0;
    std::hint::black_box(&mut wide);
    result
}

#[unsafe(no_mangle)]
pub extern "C" fn swapped(pair: Pair) -> Pair {
    Pair {
        left: pair.right,
        right: pair.left,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn reversed(triple: Triple) -> Triple {
    let [a, b, c] = triple.0;
    Triple([c, b, a])
}

/// 16 bytes of an integer travel by address and return in `xmm0`.
#[unsafe(no_mangle)]
pub extern "C" fn product(a: i128, b: u64, c: i128) -> i128 {
    a * i128::from(b) - c
}

#[unsafe(no_mangle)]
pub extern "C" fn vectors(a: __m128i, b: __m128i) -> __m128i {
    unsafe { _mm_add_epi32(a, b) }
}

/// `...` has all of its values in a row, the registers' among them.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn total(count: u32, mut rest: ...) -> f64 {
    let mut all = 0.0;
    for at in 0..count {
        all += match at % 3 {
            0 => unsafe { rest.next_arg::<f64>() },
            1 => unsafe { rest.next_arg::<i32>() }.into(),
            _ => (unsafe { rest.next_arg::<u64>() }) as f64,
        };
    }
    all
}

/// All of the registers that a callee preserves have a value here while
/// `inner` runs: `rdi`, `rsi` and `xmm6` to `xmm15` are among them.
#[unsafe(no_mangle)]
pub extern "C" fn busy(inner: extern "C" fn(u64) -> u64, start: u64, scale: f64) -> f64 {
    let whole: [u64; 9] = std::array::from_fn(|at| start.wrapping_mul(at as u64 + 3) % 1000);
    let parts: [f64; 11] = std::array::from_fn(|at| scale * (at as f64 + 0.5));
    let [a, b, c, d, e, f, g, h, i] = std::hint::black_box(whole);
    let [k, l, m, n, o, p, q, r, s, t, u] = std::hint::black_box(parts);
    let first = inner(a);
    let sum = a ^ (b << 1) ^ (c << 2) ^ (d << 3) ^ (e << 4) ^ (f << 5) ^ (g << 6) ^ (h << 7) ^ i;
    let second = inner(sum) + first;
    let parts = k - l + m * n - o + p * q - r + s * t - u;
    parts + (second + (a + b + c + d + e + f + g + h + i)) as f64
}

/// The other conventions of this processor stay apart from it.
pub extern "sysv64" fn as_elsewhere(a: u64, b: f64, c: Wide) -> f64 {
    a as f64 + b * c.first as f64 + c.second
}

pub extern "system" fn system(a: u32, _nothing: Empty, b: f64) -> f64 {
    f64::from(a) - b
}

pub extern "efiapi" fn firmware(a: u32, b: f32) -> f32 {
    a as f32 * b
}
