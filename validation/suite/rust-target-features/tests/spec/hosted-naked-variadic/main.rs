//! A naked function can have a variadic tail with any convention of C, as its
//! assembly finds the arguments. A caller passes them by the convention, and
//! `al` counts the vector registers that hold some of them.
use std::arch::naked_asm;

/// The number of vector registers its caller filled.
#[unsafe(naked)]
unsafe extern "sysv64" fn vectors(_count: i32, _: ...) -> u32 {
    naked_asm!("movzx eax, al", "ret")
}

struct Pair;

impl Pair {
    /// The third argument beside the second, which passes after `self` and
    /// before the tail.
    #[unsafe(naked)]
    unsafe extern "system" fn sum(&self, _first: u64, _: ...) -> u64 {
        naked_asm!("lea rax, [rsi + rdx]", "ret")
    }
}

/// The convention's callers belong to other systems.
#[unsafe(naked)]
pub unsafe extern "win64" fn second(_first: u64, _: ...) -> u64 {
    naked_asm!("mov rax, rdx", "ret")
}

fn main() {
    let through: unsafe extern "sysv64" fn(i32, ...) -> u32 = vectors;
    unsafe {
        println!("{} {}", vectors(0), vectors(3, 1.5f64, 7u64, 2.5f64));
        println!("{}", through(1, 0.5f64));
        println!("{}", Pair.sum(40, 2u64, 1u64));
    }
}
