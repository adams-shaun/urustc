//! `#[inline(always)]` on a function with `#[target_feature]`: it is inlined
//! into callers that have its features, and called by the others.

use std::arch::x86_64::*;

#[inline(always)]
#[target_feature(enable = "avx2")]
fn add(a: __m256i, b: __m256i) -> __m256i {
    _mm256_add_epi32(a, b)
}

/// Has the features and more.
#[target_feature(enable = "avx2,bmi1")]
fn both(values: [i32; 8]) -> [i32; 8] {
    let a = unsafe { _mm256_loadu_si256(values.as_ptr().cast()) };
    let doubled = add(a, a);
    unsafe { std::mem::transmute(add(doubled, a)) }
}

#[inline(always)]
#[target_feature(enable = "avx2")]
fn sum(values: &[i32; 8]) -> i32 {
    let whole = unsafe { _mm256_loadu_si256(values.as_ptr().cast()) };
    let halves = _mm_add_epi32(
        _mm256_castsi256_si128(whole),
        _mm256_extracti128_si256::<1>(whole),
    );
    let pairs = _mm_hadd_epi32(halves, halves);
    _mm_cvtsi128_si32(_mm_hadd_epi32(pairs, pairs))
}

/// Has none of them, so it cannot take the bodies.
fn plain(values: [i32; 8]) -> i32 {
    unsafe { sum(&both(values)) + sum(&values) }
}

#[cfg(safe)]
fn safe(values: [i32; 8]) -> i32 {
    sum(&values)
}

fn main() {
    println!("{:?}", unsafe { both([1, 2, 3, 4, 5, 6, 7, 8]) });
    println!("{}", plain([1, 2, 3, 4, 5, 6, 7, 8]));
    let pointer: unsafe fn(&[i32; 8]) -> i32 = sum;
    println!("{}", unsafe { pointer(&[9; 8]) });
}
