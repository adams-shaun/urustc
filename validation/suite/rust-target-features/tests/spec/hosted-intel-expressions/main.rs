//! Sums in Intel operands: how closely their operators bind, what may stand
//! beside the brackets, addresses at a distance from a label or symbol, and
//! the `$` of the other syntax before a number.
use std::arch::{asm, global_asm};

static WORDS: [u64; 4] = [10, 20, 30, 40];

macro_rules! value {
    ($text:literal) => {{
        let value: i64;
        unsafe { asm!(concat!("mov {}, ", $text), out(reg) value) };
        value
    }};
}

fn numbers() -> [i64; 8] {
    [
        value!("1 + 2 << 3"),
        value!("6 & 3 + 1"),
        value!("-8 >> 1"),
        value!("not 5 and 7 or 8"),
        value!("17 mod 5 shl 2"),
        value!("0x10 - 4 * 2 xor 1"),
        value!("0ffh"),
        value!("((1 | 2) + 1) * (2 + 3)"),
    ]
}

/// The mark of an immediate operand in AT&T syntax means nothing here.
fn marked() -> [i64; 8] {
    let shifted: i64;
    unsafe { asm!("mov {0}, $3", "shl {0}, $$2", "add {0}, $1", out(reg) shifted) };
    [
        value!("$5"),
        value!("$$5"),
        value!("$-3"),
        value!("-$3"),
        value!("$3 + 4"),
        value!("3 * $4"),
        value!("$(2 + 3)"),
        shifted,
    ]
}

fn elements(words: &[u64; 4], index: usize) -> [u64; 5] {
    let mut read = [0; 5];
    unsafe {
        asm!(
            "mov {t}, [{w}].8", "mov [{r}], {t}",
            "mov {t}, 8[{w}][{i} * 8].8", "mov [{r}].8, {t}",
            "mov {t}, [{w} + ({i} * 8)] - 8 + 16", "mov [{r}] - 8 + 24, {t}",
            "mov {t}, qword ptr [({w} + 4) + (2 << 1)]", "mov [{r} + 24], {t}",
            "push 7", "xor {t:e}, {t:e}", "mov {t}, [{t} + rsp]", "add rsp, 8", "mov [{r}].32, {t}",
            w = in(reg) words, i = in(reg) index, r = in(reg) &raw mut read, t = out(reg) _,
        );
    }
    read
}

/// The operand of `lea` is at a distance from a label or a symbol.
fn distances() -> (u64, u64) {
    let (label, far, word): (u64, u64, u64);
    unsafe {
        asm!("lea {}, [rip + 2f]", "lea {}, [rip + 2f + 12]", "2:", out(reg) label, out(reg) far);
        asm!("mov {}, [rip + {} + 2 * 8]", out(reg) word, sym WORDS);
    }
    (far - label, word)
}

/// `short` leaves the jump to the assembler, and a branch can skip code.
fn branches(value: u32) -> u32 {
    let result;
    unsafe {
        asm!(
            "test {0:e}, {0:e}",
            "jz short 3f",
            "jmp 2f + 2",
            "2: ud2",
            "add {0:e}, 5",
            "3:",
            inout(reg) value => result,
        );
    }
    result
}

global_asm!(
    ".globl entered",
    "entered:",
    "xor eax, eax",
    "add eax, 3",
    "ret",
    ".globl behind",
    "behind:",
    "mov eax, edi",
    "jmp entered + 2",
);

unsafe extern "sysv64" {
    fn entered() -> u32;
    fn behind(value: u32) -> u32;
}

#[cfg(SEGMENT)]
fn rejected() -> i64 {
    value!("fs:qword ptr [0]")
}

#[cfg(PLACE)]
fn rejected() -> i64 {
    value!(".")
}

#[cfg(MINUS)]
fn rejected() -> i64 {
    value!("5 - -3")
}

#[cfg(REGISTER)]
fn rejected() -> i64 {
    value!("rax[4]")
}

fn main() {
    println!("{:?}", numbers());
    println!("{:?}", marked());
    println!("{:?}", elements(&WORDS, 1));
    println!("{:?}", distances());
    println!("{} {}", branches(0), branches(2));
    println!("{:?}", unsafe { (entered(), behind(4)) });
    #[cfg(any(SEGMENT, PLACE, MINUS, REGISTER))]
    rejected();
}
