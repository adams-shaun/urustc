//! Assembly as Windows' objects have it: no visibilities and no sizes of
//! symbols, and the convention's own registers.
#![feature(thread_local)]
use std::arch::{asm, global_asm, naked_asm};

#[unsafe(naked)]
extern "C" fn third(_a: u64, _b: u64, _c: u64) -> u64 {
    naked_asm!("lea rax, [r8 + r8]", "add rax, rcx", "ret")
}

/// The caller leaves 32 bytes above the return address for the callee, which
/// calls another function here.
#[unsafe(naked)]
extern "C" fn through(_value: u64) -> u64 {
    naked_asm!(
        "mov [rsp + 8], rcx",
        "sub rsp, 40",
        "call {add}",
        "add rsp, 40",
        "sub rax, [rsp + 8]",
        "ret",
        add = sym add,
    )
}

extern "C" fn add(value: u64) -> u64 {
    value + LIMIT
}

static LIMIT: u64 = 1000;

global_asm!(
    ".def module_sum; .scl 2; .type 32; .endef",
    ".globl module_sum",
    "module_sum:",
    "mov rax, rcx",
    "add rax, rdx",
    "add rax, qword ptr [rip + module_step]",
    "add rax, qword ptr [rip + {limit}]",
    "ret",
    ".section .rdata,\"dr\"",
    ".p2align 3",
    "module_step:",
    ".quad 5",
    // Four bytes hold a place from the start of the image, or of a section.
    ".globl module_places",
    "module_places:",
    ".rva module_sum, module_step + 8",
    ".secrel32 {level}",
    ".text",
    // The distance of a thread's variable from its block's start.
    ".globl module_level",
    "module_level:",
    "mov eax, dword ptr [rip + _tls_index]",
    "mov rcx, qword ptr gs:[0x58]",
    "mov rax, qword ptr [rcx + 8*rax]",
    "mov eax, dword ptr [rax + {level}@SECREL32]",
    "ret",
    // Of several such sections a program has one.
    ".section .text$shared,\"xr\",discard,module_shared",
    ".globl module_shared",
    "module_shared:",
    "mov eax, 77",
    "ret",
    limit = sym LIMIT,
    level = sym LEVEL,
);

// A flag that no section has, what only ELF has, and a description without a
// symbol.
#[cfg(odd_flag)]
global_asm!(".section .mine,\"q\"");
#[cfg(elf_section)]
global_asm!(".section .mine,\"a\",@progbits");
#[cfg(elf_type)]
global_asm!(".type module_sum, @function");
#[cfg(elf_visibility)]
global_asm!(".hidden module_sum");
#[cfg(no_symbol)]
global_asm!(".scl 2");

#[thread_local]
static LEVEL: std::cell::Cell<u32> = std::cell::Cell::new(41);

unsafe extern "C" {
    fn module_sum(a: u64, b: u64) -> u64;
    fn module_level() -> u32;
    fn module_shared() -> u32;
    static module_places: [u32; 3];
    static __ImageBase: u8;
}

fn main() {
    println!("{} {}", third(1, 2, 30), through(7));
    println!("{}", unsafe { module_sum(100, 20) });
    LEVEL.set(LEVEL.get() + 1);
    println!("{} {}", unsafe { module_level() }, unsafe {
        module_shared()
    });
    let image = &raw const __ImageBase;
    let [code, end, level] = unsafe { module_places };
    let after = unsafe { image.add(end as usize).cast::<u64>().sub(1).read() };
    let is_code = image.wrapping_add(code as usize) == module_sum as *const u8;
    println!("{is_code} {after} {}", level % 4);
    // A call takes with it what the convention does not preserve. That is
    // neither `rsi` nor `rdi`, nor the last ten vector registers.
    let (kept, kept_too, result): (u64, u64, u64);
    unsafe {
        asm!(
            "sub rsp, 32",
            "call {}",
            "add rsp, 32",
            sym third,
            inout("rcx") 5u64 => _,
            in("r8") 10u64,
            lateout("rax") result,
            inout("rsi") 11u64 => kept,
            inout("rdi") 22u64 => kept_too,
            clobber_abi("C"),
        );
    }
    println!("{result} {kept} {kept_too}");
    // The thread's own block says where it is.
    let (block, inside): (u64, u64);
    unsafe {
        asm!("mov {}, qword ptr gs:[0x30]", out(reg) block);
        asm!("mov {}, qword ptr [{} + 0x30]", out(reg) inside, in(reg) block);
    }
    println!("{}", block == inside);
}
