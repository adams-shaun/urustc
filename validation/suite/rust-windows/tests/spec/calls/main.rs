//! The convention of 64-bit Windows, between two crates.
use callee::*;
use std::arch::x86_64::{__m128i, _mm_setr_epi32};

extern "C" fn clobbers(value: u64) -> u64 {
    // Uses as many registers as it likes, and has to restore some.
    let many: [u64; 12] = std::array::from_fn(|at| value.rotate_left(at as u32));
    let many = std::hint::black_box(many);
    let floats = std::hint::black_box(many.map(|one| one as f64 + 0.25));
    let product = floats.iter().zip(&many).map(|(a, &b)| a * (b % 7) as f64);
    product.sum::<f64>() as u64 % 100
}

type Mixed = extern "C" fn(u8, f64, Pair, f32, Triple, i16, f64, Wide) -> f64;

fn main() {
    let pair = Pair {
        left: 1.5,
        right: -2.25,
    };
    let wide = Wide {
        first: 40,
        second: 0.125,
    };
    let triple = Triple([7, 8, 9]);
    let mixed: Mixed = std::hint::black_box(mixed);
    println!("{}", mixed(200, 0.5, pair, 4.0, triple, -300, 1e3, wide));
    println!("{:?} {:?}", emptied(wide, pair), wide);
    println!("{:?} {:?}", swapped(pair), reversed(triple));
    println!("{}", product(-(1 << 90), 1 << 20, 77));
    let four = unsafe { _mm_setr_epi32(1, 2, 3, 4) };
    let sum = unsafe { std::mem::transmute::<__m128i, [i32; 4]>(vectors(four, four)) };
    println!("{sum:?}");
    println!("{}", unsafe {
        total(5, 0.5f64, -3i32, 1u64 << 33, 2.25f64, 9i32)
    });
    println!("{}", busy(clobbers, 12345, 1.25));
    println!("{}", as_elsewhere(3, 0.5, wide));
    println!("{} {}", system(9, Empty, 0.5), firmware(3, 1.5));
}
