//! The one block of a naked function may be one of several, as configuration decides.
use std::arch::naked_asm;

#[unsafe(naked)]
extern "sysv64" fn first(_number: u32) -> u32 {
    #[cfg(target_pointer_width = "64")]
    naked_asm!("lea eax, [rdi + 1]", "ret");
    #[cfg(not(target_pointer_width = "64"))]
    naked_asm!("this is no instruction");
}

#[unsafe(naked)]
extern "sysv64" fn second(_number: u32) -> u32 {
    #[cfg(not(target_pointer_width = "64"))]
    {
        naked_asm!("this is no instruction")
    }
    #[cfg(target_pointer_width = "64")]
    {
        naked_asm!("lea eax, [rdi + 2]", "ret")
    }
}

#[unsafe(naked)]
extern "sysv64" fn third(_number: u32) -> u32 {
    #[cfg(target_pointer_width = "16")]
    let _word = 2;
    #[cfg(target_pointer_width = "64")]
    naked_asm!("lea eax, [rdi + 3]", "ret")
}

#[cfg(any(NEITHER, BOTH))]
#[unsafe(naked)]
extern "sysv64" fn wrong() {
    #[cfg(BOTH)]
    naked_asm!("ret");
    #[cfg(BOTH)]
    naked_asm!("ret");
}

fn main() {
    println!("{} {} {}", first(10), second(10), third(10));
}
