//! Calls by the C convention of 64-bit Windows, seen from the registers.

#![allow(improper_ctypes_definitions)]
#![feature(f128)]

use std::arch::naked_asm;
use std::hint::black_box;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Big([u32; 5]);

#[repr(C)]
struct Nothing {}

/// Returns its first argument past the four in registers. The caller has
/// left 32 bytes for those, which this overwrites, below it.
#[unsafe(naked)]
extern "win64" fn fifth(_a: u64, _b: u64, _c: u64, _d: u64, _e: u64, _f: u64) -> u64 {
    naked_asm!(
        "mov qword ptr [rsp + 8], 0",
        "mov qword ptr [rsp + 16], 0",
        "mov qword ptr [rsp + 24], 0",
        "mov qword ptr [rsp + 32], 0",
        "mov rax, [rsp + 40]",
        "add rax, [rsp + 48]",
        "ret",
    )
}

/// The second argument's general register: a variadic float is there too.
#[unsafe(naked)]
unsafe extern "win64" fn second_bits(_first: u32, _: ...) -> u64 {
    naked_asm!("mov rax, rdx", "ret")
}

/// An `f128` returns in memory, whose address is in front of the arguments.
#[unsafe(naked)]
extern "win64" fn from_halves(_low: u64, _high: u64) -> f128 {
    naked_asm!("mov [rcx], rdx", "mov [rcx + 8], r8", "mov rax, rcx", "ret")
}

extern "win64" fn negated(number: &f128) -> f128 {
    -*number
}

/// Calls `f(number)` and returns the upper half of what it put in memory.
#[unsafe(naked)]
extern "win64" fn upper_half(_f: extern "win64" fn(&f128) -> f128, _number: &f128) -> u64 {
    naked_asm!(
        "sub rsp, 56",
        "mov rax, rcx",
        "lea rcx, [rsp + 32]",
        "call rax",
        "mov rax, [rax + 8]",
        "add rsp, 56",
        "ret",
    )
}

/// Calls `f(a, b)` with a pattern in every register that a function of this
/// convention preserves, and returns the bits that changed.
#[unsafe(naked)]
extern "win64" fn changed(_f: extern "win64" fn(f64, f64) -> f64, _a: f64, _b: f64) -> u64 {
    naked_asm!(
        "push rbx",
        "push rbp",
        "push rdi",
        "push rsi",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "sub rsp, 40",
        "mov eax, 0x5a5a5a5a",
        "mov rbx, rax",
        "mov rbp, rax",
        "mov rdi, rax",
        "mov rsi, rax",
        "mov r12, rax",
        "mov r13, rax",
        "mov r14, rax",
        "mov r15, rax",
        "movq xmm6, rax",
        "movq xmm7, rax",
        "movq xmm8, rax",
        "movq xmm9, rax",
        "movq xmm10, rax",
        "movq xmm11, rax",
        "movq xmm12, rax",
        "movq xmm13, rax",
        "movq xmm14, rax",
        "movq xmm15, rax",
        "movapd xmm0, xmm1",
        "movapd xmm1, xmm2",
        "call rcx",
        "mov eax, 0x5a5a5a5a",
        "movq xmm0, rax",
        "xor rbx, rax",
        "xor rbp, rax",
        "xor rdi, rax",
        "xor rsi, rax",
        "xor r12, rax",
        "xor r13, rax",
        "xor r14, rax",
        "xor r15, rax",
        "or rbx, rbp",
        "or rbx, rdi",
        "or rbx, rsi",
        "or rbx, r12",
        "or rbx, r13",
        "or rbx, r14",
        "or rbx, r15",
        "pxor xmm6, xmm0",
        "pxor xmm7, xmm0",
        "pxor xmm8, xmm0",
        "pxor xmm9, xmm0",
        "pxor xmm10, xmm0",
        "pxor xmm11, xmm0",
        "pxor xmm12, xmm0",
        "pxor xmm13, xmm0",
        "pxor xmm14, xmm0",
        "pxor xmm15, xmm0",
        "por xmm6, xmm7",
        "por xmm6, xmm8",
        "por xmm6, xmm9",
        "por xmm6, xmm10",
        "por xmm6, xmm11",
        "por xmm6, xmm12",
        "por xmm6, xmm13",
        "por xmm6, xmm14",
        "por xmm6, xmm15",
        "movq rax, xmm6",
        "or rax, rbx",
        "add rsp, 40",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rsi",
        "pop rdi",
        "pop rbp",
        "pop rbx",
        "ret",
    )
}

extern "win64" fn alone(a: f64, b: f64) -> f64 {
    a * b + 1.0
}

/// Calls functions of the platform's convention, which preserve none of the
/// vector registers.
extern "win64" fn calling(a: f64, b: f64) -> f64 {
    black_box(a).powf(black_box(b)) + black_box(a).sin()
}

/// Has more floats at once than there are registers to spare.
extern "win64" fn crowded(a: f64, b: f64) -> f64 {
    let mut x: [f64; 16] = std::array::from_fn(|i| a + b * i as f64);
    for round in 0..3 {
        let old = x;
        for i in 0..16 {
            x[i] = old[(i * 7 + round) % 16] * 0.5 + old[(i * 5 + 1) % 16];
        }
    }
    x.iter().sum()
}

/// A result past eight bytes is in memory, at the address of the first
/// argument, and an `i128` has its address in the caller's copy.
extern "win64" fn grow(mut big: Big, _: Nothing, by: u32, wide: i128) -> Big {
    big.0[0] += by;
    big.0[4] += (wide >> 100) as u32;
    big
}

extern "win64" fn widen(low: u64, high: u64) -> i128 {
    (high as i128) << 64 | low as i128
}

extern "win64-unwind" fn fail(what: Big) -> u32 {
    if what.0[0] == 1 {
        panic!("one");
    }
    what.0[0]
}

fn apply(f: &dyn Fn(Big, Nothing, u32, i128) -> Big, big: Big) -> Big {
    f(big, Nothing {}, 2, 1 << 101)
}

fn main() {
    println!("{}", fifth(1, 2, 3, 4, 50, 600));
    println!("{:x}", unsafe { second_bits(1, black_box(1.5f64)) });
    for f in [alone, calling, crowded] {
        println!("{:x} {:.3}", changed(f, 2.0, 3.0), f(2.0, 3.0));
    }
    let big = Big([1, 2, 3, 4, 5]);
    println!(
        "{:?} {:?} {big:?}",
        grow(big, Nothing {}, 10, 3 << 100),
        apply(&grow, big)
    );
    println!("{:x}", widen(black_box(5), black_box(0xab)));
    let number = from_halves(black_box(7), black_box(0x3fff << 48));
    println!("{:x} {:x}", number.to_bits(), upper_half(negated, &number));
    let caught = catch_unwind(AssertUnwindSafe(|| fail(big)));
    println!("{} {}", caught.is_err(), fail(Big([7; 5])));
}
