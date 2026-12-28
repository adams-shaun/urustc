//! Since Rust 1.99 a vector register of `asm!` takes 128-bit integers. A
//! general register is too small for one.

use std::arch::asm;

fn swap(value: u128) -> u128 {
    let result;
    // SAFETY: the instruction reads and writes the two operands alone.
    unsafe {
        asm!("pshufd {0}, {1}, 0x4e", out(xmm_reg) result, in(xmm_reg) value,
             options(pure, nomem, nostack));
    }
    result
}

/// Adds the two halves apart.
fn add_halves(mut left: i128, right: i128) -> i128 {
    // SAFETY: as above.
    unsafe {
        asm!("paddq {0}, {1}", inout(xmm_reg) left, in(xmm_reg) right,
             options(pure, nomem, nostack));
    }
    left
}

fn clear(value: u128) -> i128 {
    let result: i128;
    // SAFETY: as above.
    unsafe {
        asm!("pxor {0}, {0}", inout(xmm_reg) value => result, options(pure, nomem, nostack));
    }
    result
}

#[target_feature(enable = "avx")]
fn copy(value: u128) -> u128 {
    let result: u128;
    // SAFETY: as above, and the caller has AVX.
    unsafe {
        asm!("vmovaps {0:x}, {1:x}", out(ymm_reg) result, in(ymm_reg) value,
             options(pure, nomem, nostack));
    }
    result
}

fn main() {
    let value = 0x0123456789abcdef_fedcba9876543210;
    println!("{:x}", swap(value));
    println!("{} {}", add_halves(5, 9), add_halves(u64::MAX.into(), 1));
    println!("{}", clear(value));
    if is_x86_feature_detected!("avx") {
        // SAFETY: the processor has AVX.
        assert_eq!(unsafe { copy(value) }, value);
    }
    #[cfg(general)]
    // SAFETY: the template is a comment.
    unsafe {
        asm!("/* {0} */", in(reg) value);
    }
}
