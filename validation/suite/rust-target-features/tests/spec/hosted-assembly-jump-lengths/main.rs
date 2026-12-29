//! The length of jumps within assembly: two bytes where the label is near.
#![cfg(target_arch = "x86_64")]
use std::arch::{asm, naked_asm};

/// Leaves the length of its own jump.
#[unsafe(naked)]
extern "C" fn own_jump() -> u32 {
    naked_asm!(
        "lea rcx, [rip + 2f]",
        "lea rax, [rip + 3f]",
        "sub eax, ecx",
        "2: jmp 4f",
        "3: ud2",
        "4: ret",
    )
}

/// The lengths of jumps over `GAP` bytes, forwards and backwards.
fn lengths<const GAP: usize>() -> [u64; 3] {
    let (first, second, third, end): (u64, u64, u64, u64);
    unsafe {
        asm!(
            "lea {0}, [rip + 2f]",
            "lea {1}, [rip + 3f]",
            "lea {2}, [rip + 5f]",
            "lea {3}, [rip + 6f]",
            "2: jmp 4f",
            "3: .skip {gap}, 0x90",
            "4: test {0}, {0}",
            "5: jz 3b",
            "6:",
            out(reg) first,
            out(reg) second,
            out(reg) third,
            out(reg) end,
            gap = const GAP,
        );
    }
    [second - first, end - third, third - second]
}

fn collatz(start: u64) -> u32 {
    let steps: u32;
    unsafe {
        asm!(
            "xor {steps:e}, {steps:e}",
            "2: cmp {n}, 1",
            "je 5f",
            "inc {steps:e}",
            "test {n:l}, 1",
            "jnz 3f",
            "shr {n}, 1",
            "jmp 2b",
            "3: lea {n}, [{n} + {n} * 2 + 1]",
            "jmp 2b",
            "5:",
            n = inout(reg) start => _,
            steps = out(reg) steps,
        );
    }
    steps
}

fn main() {
    println!("{}", own_jump());
    println!("{:?} {:?}", lengths::<100>(), lengths::<200>());
    println!("{} {}", collatz(1), collatz(27));
}
