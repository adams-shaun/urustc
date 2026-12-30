//! A library of functions that are assembly alone.

use std::arch::naked_asm;

pub trait Shape {
    const SIDES: u32;

    extern "sysv64" fn area(side: u32) -> u32;
}

static OFFSET: u32 = 1000;

/// Compiled here, for the static is this crate's.
#[unsafe(naked)]
pub extern "sysv64" fn offset(value: u32) -> u32 {
    naked_asm!("mov eax, dword ptr [rip + {}]", "add eax, edi", "ret", sym OFFSET)
}

/// Compiled where `S` is known.
#[unsafe(naked)]
pub extern "sysv64" fn prism<S: Shape>(side: u32) -> u32 {
    naked_asm!(
        "push rbx",
        "mov ebx, edi",
        "call {area}",
        "add eax, eax",
        "imul ebx, ebx, {sides}",
        "add eax, ebx",
        "pop rbx",
        "ret",
        area = sym S::area,
        sides = const S::SIDES,
    )
}

pub struct Word(pub u64);

impl Word {
    /// The address of the word is the first argument.
    #[unsafe(naked)]
    pub extern "sysv64" fn swap(&mut self, value: u64) -> u64 {
        naked_asm!("mov rax, rsi", "xchg rax, qword ptr [rdi]", "ret")
    }
}

#[inline]
pub fn offset_twice(value: u32) -> u32 {
    offset(offset(value))
}
