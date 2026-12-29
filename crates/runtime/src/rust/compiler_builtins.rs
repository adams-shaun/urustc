//! The crate that std's sources name for the compiler's helper functions.
//! The linker takes most of them from libgcc and libm. Here are the
//! functions of `f16` that core names, which neither has and the compiler
//! expands, and the products and quotients of complex numbers (C's Annex
//! G), whose results are compiler-rt's in every special case. A program may
//! have the same functions from C, so these are weak.
#![feature(
    compiler_builtins,
    complex_numbers,
    core_intrinsics,
    f128,
    f16,
    linkage
)]
#![allow(internal_features)]
#![no_std]
#![compiler_builtins]

use core::intrinsics;
use core::num::Complex;

macro_rules! expanded {
    ($($name:ident = $intrinsic:ident($($x:ident),+);)+) => {$(
        #[linkage = "weak"]
        #[unsafe(no_mangle)]
        extern "C" fn $name($($x: f16),+) -> f16 {
            intrinsics::$intrinsic($($x),+)
        }
    )+};
}

expanded! {
    ceilf16 = ceil(x);
    floorf16 = floor(x);
    fmaf16 = fma(x, y, z);
    roundevenf16 = round_ties_even(x);
    roundf16 = round(x);
    sqrtf16 = sqrt(x);
    truncf16 = trunc(x);
}

macro_rules! complex {
    ($abi:literal, $float:ident, $bits:ident, $product:ident, $quotient:ident) => {
        const _: () = {
            const FRACTION: i32 = $float::MANTISSA_DIGITS as i32 - 1;
            const MAX: i32 = $float::MAX_EXP - 1;

            /// The exponent of finite `x`, which is not zero.
            fn exponent(x: $float) -> i32 {
                let bits = x.abs().to_bits();
                match (bits >> FRACTION) as i32 {
                    0 => bits.ilog2() as i32 - FRACTION - (MAX - 1),
                    biased => biased - MAX,
                }
            }

            /// Two to the power `n`, which the type has.
            fn power(n: i32) -> $float {
                $float::from_bits(match n + MAX {
                    biased @ 1.. => (biased as $bits) << FRACTION,
                    below => 1 << (FRACTION - 1 + below),
                })
            }

            /// `x` times two to the power `n`, rounded once.
            fn scaled(x: $float, n: i32) -> $float {
                match n > MAX {
                    true => x * power(MAX) * power(n - MAX),
                    false => x * power(n),
                }
            }

            fn zero_if_nan(x: $float) -> $float {
                if x.is_nan() { $float::copysign(0.0, x) } else { x }
            }

            /// One if `x` is infinite and else zero, with its sign.
            fn unit(x: $float) -> $float {
                $float::copysign(if x.is_infinite() { 1.0 } else { 0.0 }, x)
            }

            /// `(a + bi) * (c + di)`.
            #[linkage = "weak"]
            #[unsafe(no_mangle)]
            extern $abi fn $product(
                mut a: $float,
                mut b: $float,
                mut c: $float,
                mut d: $float,
            ) -> Complex<$float> {
                let parts = [a * c, b * d, a * d, b * c];
                let z = Complex::new(parts[0] - parts[1], parts[2] + parts[3]);
                if !(z.re.is_nan() && z.im.is_nan()) {
                    return z;
                }
                // An infinite factor or part makes an infinite product.
                let left = a.is_infinite() || b.is_infinite();
                if left {
                    (a, b, c, d) = (unit(a), unit(b), zero_if_nan(c), zero_if_nan(d));
                }
                let right = c.is_infinite() || d.is_infinite();
                if right {
                    (a, b, c, d) = (zero_if_nan(a), zero_if_nan(b), unit(c), unit(d));
                }
                if !left && !right {
                    if !parts.iter().any(|part| part.is_infinite()) {
                        return z;
                    }
                    (a, b) = (zero_if_nan(a), zero_if_nan(b));
                    (c, d) = (zero_if_nan(c), zero_if_nan(d));
                }
                let infinity = $float::INFINITY;
                Complex::new(infinity * (a * c - b * d), infinity * (a * d + b * c))
            }

            /// `(a + bi) / (c + di)`: the divisor is scaled to about one.
            #[linkage = "weak"]
            #[unsafe(no_mangle)]
            extern $abi fn $quotient(
                mut a: $float,
                mut b: $float,
                mut c: $float,
                mut d: $float,
            ) -> Complex<$float> {
                let (x, y) = (c.abs(), d.abs());
                let max = if x.is_nan() || x < y { y } else { x };
                let mut down = 0;
                if max.is_finite() && max != 0.0 {
                    down = -exponent(max);
                    (c, d) = (scaled(c, down), scaled(d, down));
                }
                let divisor = c * c + d * d;
                let z = Complex::new(
                    scaled((a * c + b * d) / divisor, down),
                    scaled((b * c - a * d) / divisor, down),
                );
                if !(z.re.is_nan() && z.im.is_nan()) {
                    return z;
                }
                let infinity = $float::INFINITY;
                if divisor == 0.0 && (!a.is_nan() || !b.is_nan()) {
                    let infinity = infinity.copysign(c);
                    return Complex::new(infinity * a, infinity * b);
                }
                let by = if (a.is_infinite() || b.is_infinite()) && c.is_finite() && d.is_finite() {
                    (a, b) = (unit(a), unit(b));
                    infinity
                } else if max.is_infinite() && a.is_finite() && b.is_finite() {
                    (c, d) = (unit(c), unit(d));
                    0.0
                } else {
                    return z;
                };
                Complex::new(by * (a * c + b * d), by * (b * c - a * d))
            }
        };
    };
}

complex!("Rust", f16, u16, __rust_mulhc3, __rust_divhc3);
complex!("C", f32, u32, __mulsc3, __divsc3);
complex!("C", f64, u64, __muldc3, __divdc3);
complex!("Rust", f128, u128, __rust_multc3, __rust_divtc3);
