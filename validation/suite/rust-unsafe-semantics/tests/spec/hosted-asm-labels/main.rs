#![deny(warnings)]
#![allow(unexpected_cfgs)]

#[cfg(target_arch = "x86_64")]
mod labels {
    use std::arch::{asm, global_asm, naked_asm};

    // Assembled once, so a name is right.
    global_asm!("add_one:", "lea eax, [rdi + 1]", "ret");

    unsafe extern "sysv64" {
        fn add_one(value: u32) -> u32;
    }

    #[unsafe(naked)]
    extern "sysv64" fn halve(value: u32) -> u32 {
        naked_asm!(
            "test edi, edi",
            "je zero_is_zero",
            "zero_is_zero:",
            "mov eax, edi",
            "shr eax",
            "ret"
        )
    }

    #[cfg(of_a_generic)]
    #[allow(dead_code)]
    #[unsafe(naked)]
    pub extern "sysv64" fn generic<T>() {
        naked_asm!("in_each_instance:", "ret")
    }

    pub fn count_down(mut from: u32) -> u32 {
        let mut steps = 0u32;
        unsafe {
            asm!(
                "2: test {from:e}, {from:e}",
                "je 3f",
                "inc {steps:e}; dec {from:e}",
                "jmp 2b // back:",
                "3:",
                from = inout(reg) from,
                steps = inout(reg) steps,
            );
            // Neither a segment nor what follows an instruction is a label.
            asm!("mov {0:e}, ss:[rsp]", "nop # not_this:", out(reg) _);
            #[cfg(named)]
            asm!("again: nop");
            #[cfg(second)]
            asm!("nop", "2: other: nop", "third: nop");
            #[cfg(line)]
            asm!(
                "nop
                 .Llocal: nop"
            );
            #[cfg(binary)]
            asm!("0: jmp 0b");
            #[cfg(argument)]
            asm!("part_{}: nop", const 1);
            // The last word is the crate's.
            #[allow(named_asm_labels)]
            {
                asm!("told_to:");
            }
            #[expect(binary_asm_labels)]
            {
                asm!("1: nop");
            }
        }
        steps + from
    }

    pub fn all() -> (u32, u32, u32) {
        (count_down(5), unsafe { add_one(6) }, halve(9))
    }
}

#[cfg(not(target_arch = "x86_64"))]
mod labels {
    pub fn all() -> (u32, u32, u32) {
        (5, 7, 4)
    }
}

fn main() {
    println!("{:?}", labels::all());
}
