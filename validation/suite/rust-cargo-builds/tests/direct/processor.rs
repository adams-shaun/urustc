//! Compiled for one processor after another: `cfg` tells which instructions
//! all of the crate's code can use.

use std::arch::x86_64::*;

/// The larger ones of two rows, by the way that the processor has.
fn larger(one: [i32; 4], other: [i32; 4]) -> [i32; 4] {
    #[cfg(target_feature = "sse4.1")]
    unsafe {
        let larger = _mm_max_epi32(std::mem::transmute(one), std::mem::transmute(other));
        std::mem::transmute(larger)
    }
    #[cfg(not(target_feature = "sse4.1"))]
    std::array::from_fn(|at| one[at].max(other[at]))
}

/// A C function without a feature of its own passes a vector of 256 bits.
#[cfg(target_feature = "avx")]
extern "C" fn sum(one: __m256, other: __m256) -> __m256 {
    let sum;
    unsafe { std::arch::asm!("vaddps {}, {}, {}", out(ymm_reg) sum, in(ymm_reg) one, in(ymm_reg) other) };
    sum
}

#[target_feature(enable = "ssse3")]
fn turned(row: __m128i) -> __m128i {
    _mm_shuffle_epi8(
        row,
        _mm_set_epi8(3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12),
    )
}

fn main() {
    println!("{:?}", larger([1, 5, -3, 8], [2, 4, -4, 9]));
    for (name, told) in [
        ("sse2", cfg!(target_feature = "sse2")),
        ("ssse3", cfg!(target_feature = "ssse3")),
        ("sse4.1", cfg!(target_feature = "sse4.1")),
        ("avx", cfg!(target_feature = "avx")),
        ("fxsr", cfg!(target_feature = "fxsr")),
        ("x87", cfg!(target_feature = "x87")),
    ] {
        println!("{name} {told}");
    }

    // The attribute of a function is still what makes a call safe.
    let row = [1, 2, 3, 4];
    #[cfg(not(careless))]
    let turned: [i32; 4] = unsafe { std::mem::transmute(turned(std::mem::transmute(row))) };
    #[cfg(careless)]
    let turned: [i32; 4] = {
        let row = unsafe { std::mem::transmute(row) };
        let turned = turned(row);
        unsafe { std::mem::transmute(turned) }
    };
    println!("{turned:?} {}", 1.5f64.mul_add(2.0, 0.25));

    #[cfg(target_feature = "avx")]
    unsafe {
        let ones = std::mem::transmute([1f32; 8]);
        println!("{:?}", std::mem::transmute::<_, [f32; 8]>(sum(ones, ones)));
    }
}
