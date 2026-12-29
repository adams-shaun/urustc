//! Directives within `asm!`: named numbers, tables of distances, sections and
//! numbers in other formats.
#![cfg(target_arch = "x86_64")]
use std::arch::{asm, global_asm};

global_asm!(
    ".pushsection .rodata",
    ".globl header",
    "header: .uleb128 624485, 3f - 2f",
    "2: .sleb128 -123456",
    "3: .float 0.1",
    ".double 1e100",
    ".popsection",
);

unsafe extern "C" {
    static header: [u8; 19];
}

#[unsafe(no_mangle)]
static VALUES: [u64; 3] = [10, 20, 30];

/// `.set` names a number in one place, and the symbol of another object.
fn named(values: &[u64; 3]) -> (u64, u64) {
    let (first, second);
    unsafe {
        asm!(
            ".set SIZE, 8",
            "LAST = SIZE * 2",
            "mov {0}, [{2} + LAST]",
            "mov {1:e}, 1",
            "mov {1}, [{2} + {1} * SIZE]",
            "add {1}, (SIZE + 1) * 2",
            ".set SIZE, 1",
            "sub {1}, SIZE",
            out(reg) first,
            out(reg) second,
            in(reg) values,
        );
    }
    (first, second)
}

fn static_value() -> u64 {
    let value;
    unsafe {
        asm!(
            ".set other_name, {values} + 8",
            "mov {value}, [rip + other_name]",
            value = out(reg) value,
            values = sym VALUES,
        );
    }
    value
}

fn choose(index: usize) -> u32 {
    let value: u32;
    unsafe {
        asm!(
            "lea {base}, [rip + 22f]",
            "movsxd {index}, dword ptr [{base} + {index} * 4]",
            "add {index}, {base}",
            "jmp {index}",
            ".balign 4",
            "22: .long 23f - 22b, 24f - 22b, 25f - 22b",
            "23: mov {value:e}, 100",
            "jmp 26f",
            "24: mov {value:e}, 200",
            "jmp 26f",
            "25: mov {value:e}, 300",
            "26:",
            base = out(reg) _,
            index = inout(reg) index => _,
            value = out(reg) value,
        );
    }
    value
}

#[inline(never)]
fn counted() -> u32 {
    let count: u32;
    unsafe {
        asm!(
            ".local calls_so_far",
            ".comm calls_so_far, 4, 4",
            "mov {0:e}, 1",
            "lock xadd dword ptr [rip + calls_so_far], {0:e}",
            out(reg) count,
        );
    }
    count
}

#[cfg(TWICE)]
fn rejected() {
    unsafe { asm!(".equiv SAME, 1", ".equiv SAME, 2") }
}

#[cfg(FLOAT)]
fn rejected() {
    unsafe { asm!(".float 1.x") }
}

#[cfg(UNKNOWN)]
fn rejected() {
    unsafe { asm!(".uleb128 undefined_symbol") }
}

fn main() {
    println!("{:?}", named(&VALUES));
    println!("{}", static_value());
    println!("{} {} {}", choose(0), choose(1), choose(2));
    println!("{} {}", counted(), counted());
    println!("{:?}", unsafe { &header });
    #[cfg(any(TWICE, FLOAT, UNKNOWN))]
    rejected();
}
