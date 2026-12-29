//! Names in assembly, as the linker has them: a function `add_one` of C is `_add_one` there.
//! A label in the middle of a function must not begin a part that the linker moves or drops.

use std::arch::{asm, global_asm, naked_asm};

#[cfg(target_arch = "aarch64")]
global_asm!(
    ".globl _add_one",
    "_add_one:",
    "add w0, w0, #1",
    "ret",
    // Only this file sees the next one, and nobody calls the last.
    "_from_table:",
    "adrp x8, {table}@PAGE",
    "add x8, x8, {table}@PAGEOFF",
    "ldr w0, [x8, w0, uxtw #2]",
    "cbnz w0, 1f",
    "b after",
    "1: ret",
    ".globl _between",
    "_between: brk #1",
    "after: mov w0, #99",
    "b _add_one",
    ".globl _look_up",
    "_look_up:",
    "b _from_table",
    ".globl _not_called",
    "_not_called: b _table_of_nobody",
    table = sym TABLE,
);

#[cfg(target_arch = "x86_64")]
global_asm!(
    ".globl _add_one",
    "_add_one:",
    "lea eax, [rdi + 1]",
    "ret",
    "_from_table:",
    "lea rax, [rip + {table}]",
    "mov eax, [rax + rdi * 4]",
    "test eax, eax",
    "je after",
    "ret",
    ".globl _between",
    "_between: ud2",
    "after: mov edi, 99",
    "jmp _add_one",
    ".globl _look_up",
    "_look_up:",
    "mov edi, edi",
    "jmp _from_table",
    ".globl _not_called",
    "_not_called: jmp _table_of_nobody",
    table = sym TABLE,
);

#[cfg(no_underscore)]
global_asm!(".globl add_two", "add_two: nop", "add_two: nop");
#[cfg(elf_section)]
global_asm!(".section .mine", ".byte 1");

static TABLE: [u32; 4] = [10, 20, 0, 40];

unsafe extern "C" {
    fn add_one(number: u32) -> u32;
    fn look_up(at: u32) -> u32;
    /// The byte 1 says that the name is the linker's already.
    #[link_name = "\u{1}_add_one"]
    fn same(number: u32) -> u32;
}

/// A naked function that goes on at its own label. One with `L` is not in the object, and only
/// to such a label may Arm64 branch by a condition.
#[unsafe(naked)]
extern "C" fn halve(number: u32) -> u32 {
    #[cfg(target_arch = "aarch64")]
    naked_asm!("cbz w0, Lzero", "lsr w0, w0, #1", "Lzero:", "ret");
    #[cfg(target_arch = "x86_64")]
    naked_asm!(
        "test edi, edi",
        "je Lzero",
        "Lzero:",
        "mov eax, edi",
        "shr eax",
        "ret"
    )
}

#[inline(never)]
fn double(number: u32) -> u32 {
    let result: u32;
    unsafe {
        #[cfg(target_arch = "aarch64")]
        asm!("bl {}", "bl _add_one", sym halve, inout("w0") number * 4 => result, clobber_abi("C"));
        #[cfg(target_arch = "x86_64")]
        asm!("call {}", "mov edi, eax", "call _add_one", sym halve, in("edi") number * 4,
             out("eax") result, clobber_abi("C"));
        #[cfg(elf_type)]
        asm!(".type _add_one, @function");
        #[cfg(all(reserved_register, target_arch = "aarch64"))]
        asm!("", out("x18") _);
        #[cfg(all(reserved_register, target_arch = "x86_64"))]
        asm!("", out("rbx") _);
    }
    result - 1
}

/// In Apple's assembly for Arm64 `;` begins a comment, and `%%` is between two statements.
#[cfg(target_arch = "aarch64")]
fn statements() -> u64 {
    let mut count = 0u64;
    unsafe {
        asm!("add {0}, {0}, #1; add {0}, {0}, #100", inout(reg) count);
        asm!("add {0}, {0}, #1 %% add {0}, {0}, #1", inout(reg) count);
    }
    count
}

#[cfg(target_arch = "x86_64")]
fn statements() -> u64 {
    let mut count = 0u64;
    unsafe {
        asm!("add {0}, 1; add {0}, 1", inout(reg) count);
        asm!("add {0}, 1 ## add {0}, 100", inout(reg) count);
    }
    count
}

fn main() {
    println!("{} {}", unsafe { add_one(6) }, unsafe { same(7) });
    println!("{:?}", [0, 1, 2, 3].map(|at| unsafe { look_up(at) }));
    println!("{} {} {}", halve(0), halve(9), double(21));
    println!("{}", statements());
}
