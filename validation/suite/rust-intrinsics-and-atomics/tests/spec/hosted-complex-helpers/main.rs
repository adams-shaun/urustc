//! The library multiplies and divides complex numbers by C's rules: a result
//! whose parts are both NaN is computed again when an operand was infinite.
//! LLVM's users call `__mulsc3` and its relatives for it, so a compiler has
//! to supply them. The products of every combination give one checksum.
#![feature(complex_numbers, core_float_math, f16)]

use std::hint::black_box;
use std::num::Complex;

macro_rules! check {
    ($float:ident, $($value:expr),*) => {{
        let values: &[$float] = &[$($value),*];
        let (mut sum, mut nans) = (0xcbf29ce484222325u64, 0);
        let mut add = |value: Complex<$float>| {
            for part in [value.re, value.im] {
                // A NaN's bits differ between processors.
                let bits = if part.is_nan() {
                    nans += 1;
                    77
                } else {
                    u64::from(part.to_bits())
                };
                sum = (sum ^ bits).wrapping_mul(0x100000001b3);
            }
        };
        for &a in values {
            for &b in values {
                for &c in values {
                    for &d in values {
                        let left = black_box(Complex::new(a, b));
                        let right = black_box(Complex::new(c, d));
                        add(left * right);
                        add(left / right);
                    }
                }
            }
        }
        println!("{} {nans} {sum:016x}", stringify!($float));
    }};
}

fn main() {
    let product: Complex<f64> = black_box(Complex::new(1.0, 2.0)) * Complex::new(3.0, -1.0);
    println!("{} {}", product.re, product.im);
    let infinite: Complex<f64> =
        Complex::new(f64::INFINITY, f64::NAN) * black_box(Complex::new(1.0, 1.0));
    println!("{}", infinite.re.is_infinite() || infinite.im.is_infinite());

    check!(
        f16,
        0.0,
        -0.0,
        1.0,
        -2.5,
        3.1415,
        f16::INFINITY,
        f16::NEG_INFINITY,
        f16::NAN,
        f16::MAX,
        f16::from_bits(1)
    );
    check!(
        f32,
        0.0,
        -0.0,
        1.0,
        -2.5,
        3.1415,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::MAX,
        f32::from_bits(1)
    );
    check!(
        f64,
        0.0,
        -0.0,
        1.0,
        -2.5,
        3.1415,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::MAX,
        f64::from_bits(1)
    );

    // The same rounding in a constant and through `core`'s own path.
    const DOWN: f64 = 2.5f64.floor();
    const EVEN: f32 = (-2.5f32).round_ties_even();
    const FUSED: f64 = 2.0f64.mul_add(3.0, 1.0);
    println!(
        "{DOWN} {EVEN} {FUSED} {}",
        core::f64::math::floor(black_box(1.5))
    );
}
