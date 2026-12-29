//! Thread-local storage in assembly: its sections, and the relocations that
//! name a variable's place in the storage of the running thread.
#![cfg(target_arch = "x86_64")]
use std::arch::{asm, global_asm};
use std::thread;

global_asm!(
    ".section .tdata.steps, \"awT\", @progbits",
    ".balign 8",
    ".globl steps",
    "steps: .quad 5, 6",
    ".size steps, 16",
    ".section .tbss.total, \"awT\", @nobits",
    ".balign 8",
    "total: .zero 8",
    ".text",
    ".globl advance",
    "advance:",
    "mov rax, qword ptr fs:[steps@TPOFF + 8]",
    "add rax, qword ptr fs:[total@TPOFF]",
    "mov qword ptr fs:[total@TPOFF], rax",
    "ret",
);

unsafe extern "C" {
    fn advance() -> u64;
}

/// The first two words by their offset from the thread pointer.
fn by_offset() -> [u64; 2] {
    let (first, second): (u64, u64);
    unsafe {
        asm!(
            "mov {base}, qword ptr fs:[0]",
            "mov {first}, [{base} + steps@TPOFF]",
            "mov {base}, offset steps@TPOFF",
            "mov {second}, fs:[{base} + 8]",
            base = out(reg) _,
            first = out(reg) first,
            second = out(reg) second,
        );
    }
    [first, second]
}

/// Changes the first word through its slot in the global offset table.
fn replace(value: u64) -> u64 {
    let old;
    unsafe {
        asm!(
            "mov {place}, qword ptr [rip + steps@GOTTPOFF]",
            "xchg {value}, qword ptr fs:[{place}]",
            place = out(reg) _,
            value = inout(reg) value => old,
        );
    }
    old
}

#[cfg(SHORT)]
fn rejected() {
    unsafe { asm!("movabs {}, offset steps@TLSGD", out(reg) _) }
}

#[cfg(WIDTH)]
fn rejected() {
    unsafe { asm!("mov {}, [rip + steps@TPOF]", out(reg) _) }
}

fn main() {
    println!("{:?} {} {:?}", by_offset(), replace(9), by_offset());
    let other = thread::spawn(|| (by_offset(), unsafe { [advance(), advance()] }));
    println!("{:?}", other.join().unwrap());
    println!("{} {}", unsafe { advance() }, replace(1));
    #[cfg(any(SHORT, WIDTH))]
    rejected();
}
