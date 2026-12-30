//! A `$` may be in the name of a symbol, behind its first character. In front of a number it is
//! the mark of a constant.
use std::arch::{asm, global_asm};

global_asm!(
    ".globl table$first",
    ".globl sum$all",
    "sum$all: lea rcx, [rip + table$first]",
    "mov eax, dword ptr [rcx]",
    "add eax, dword ptr [rip + table$first + 4]",
    "jmp done$1",
    "ud2",
    "done$1: ret",
    ".data",
    ".p2align 2",
    "table$first: .long 30, 12",
    "limit$ = 5",
    ".text",
);

global_asm!(
    ".globl next$",
    "next$: leal limit$(%rdi), %eax",
    "addl $limit$, %eax",
    "addl $1,%eax",
    "ret",
    options(att_syntax),
);

unsafe extern "sysv64" {
    #[link_name = "table$first"]
    static FIRST: [u32; 2];
    #[link_name = "sum$all"]
    fn sum() -> u32;
    #[link_name = "next$"]
    fn next(number: u32) -> u32;
}

/// The name of a definition is as free.
#[unsafe(export_name = "twice$2")]
extern "sysv64" fn twice(number: u32) -> u32 {
    number * 2
}

fn main() {
    let result: u32;
    unsafe {
        asm!("call {}", sym twice, in("edi") 21, lateout("eax") result, clobber_abi("C"));
        println!("{:?} {} {} {result} {}", FIRST, sum(), next(1), twice(4));
    }
}
