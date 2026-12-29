//! Definitions that give way to others, and a function that the system may lack.
#![feature(linkage)]

/// It replaces the function of the library, whose own calls get here too.
#[unsafe(no_mangle)]
extern "C" fn hook(number: i32) -> i32 {
    number * 10
}

#[unsafe(no_mangle)]
static HOOK_LIMITS: [i32; 2] = [70, 80];

unsafe extern "C" {
    // The address of a function that a system may not have yet. The linker looks for the name
    // all the same: one that no library lists is an error.
    #[linkage = "extern_weak"]
    #[link_name = "getentropy"]
    static ENTROPY: Option<unsafe extern "C" fn(*mut u8, usize) -> i32>;
}

fn main() {
    println!("{} {:?} {}", hooks::twice(1), hooks::limits(), hooks::own());
    let mut bytes = [0; 32];
    let filled = unsafe { ENTROPY.map(|function| function(bytes.as_mut_ptr(), bytes.len())) };
    println!("{filled:?} {}", bytes != [0; 32]);
}
