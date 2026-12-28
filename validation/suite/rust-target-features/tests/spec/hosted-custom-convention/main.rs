// Functions of convention `"custom"`: only assembly knows where their
// arguments are, so it calls them. Rust passes their addresses on.
use std::any::type_name;
use std::arch::{asm, global_asm, naked_asm};

// The value is in `rax`, and stays there.
#[unsafe(naked)]
unsafe extern "custom" fn double() {
    naked_asm!("add rax, rax", "ret")
}

global_asm!(".globl step_down", "step_down:", "dec rax", "ret");

unsafe extern "custom" {
    fn step_down();
}

trait Step {
    const BY: u64;

    #[unsafe(naked)]
    unsafe extern "custom" fn step() {
        naked_asm!("add rax, {}", "ret", const Self::BY)
    }
}

struct Seven;

impl Step for Seven {
    const BY: u64 = 7;
}

type Custom = unsafe extern "custom" fn();

fn call(function: Custom, value: u64) -> u64 {
    let result;
    // SAFETY: each function below changes `rax` alone.
    unsafe { asm!("call {}", in(reg) function, inout("rax") value => result) };
    result
}

fn main() {
    let functions: [Custom; 3] = [double, step_down, Seven::step];
    println!("{:?}", functions.map(|function| call(function, 20)));
    let mut value = 1u64;
    for function in functions {
        value = call(function, value);
    }
    unsafe { asm!("call {}", sym double, inout("rax") value) };
    println!("{value} {}", type_name::<Custom>());
}
