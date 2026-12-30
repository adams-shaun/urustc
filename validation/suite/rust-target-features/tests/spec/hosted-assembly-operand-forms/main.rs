//! Instructions whose operands choose between encodings: 64-bit addresses,
//! `nop` with an operand, counted branches and transactions.
#![cfg(target_arch = "x86_64")]
use std::arch::{asm, global_asm, naked_asm};

/// Reads and writes through the forms of `movabs` for the accumulator.
#[unsafe(naked)]
extern "sysv64" fn stored(place: *mut u64) -> u64 {
    naked_asm!(
        "xor eax, eax",
        "mov rcx, rdi",
        "jrcxz 2f",
        "mov rax, [rdi]",
        "nop dword ptr [rax + rax * 8 + 512]",
        "2: rep ret",
    )
}

fn powers(count: u64) -> u64 {
    let result;
    unsafe {
        asm!(
            "mov eax, 1",
            "2: lea rax, [rax + rax * 2]",
            "nop word ptr cs:[rax + rax + 512]",
            "data16 nop",
            "loop 2b",
            inout("rcx") count => _,
            out("rax") result,
        );
    }
    result
}

global_asm!(
    ".globl sizes",
    "sizes: .byte 3f - 2f, 4f - 3f, 5f - 4f, 6f - 5f, 7f - 6f",
    "2: nop rax",
    "3: xbegin 2b",
    "4: movabs rax, [0x1122334455]",
    "5: jmp fword ptr [rax]",
    "6: xabort 7",
    "7:",
);

unsafe extern "sysv64" {
    static sizes: [u8; 5];
}

#[cfg(ACCUMULATOR)]
fn rejected() {
    unsafe { asm!("movabs rcx, sizes", out("rcx") _) }
}

#[cfg(BYTE)]
fn rejected() {
    unsafe { asm!("nop al") }
}

fn main() {
    let mut word = 41;
    println!("{} {}", stored(&mut word), stored(std::ptr::null_mut()));
    println!("{} {}", powers(1), powers(5));
    println!("{:?}", unsafe { sizes });
    #[cfg(any(ACCUMULATOR, BYTE))]
    rejected();
}
