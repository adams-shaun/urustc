// A result `impl Trait` hides its type from callers, not from the linker name:
// the function has one body, which is called with the hidden type's layout.
#![allow(improper_ctypes_definitions)]

use library::{Label, adder, widened};

mod own {
    pub struct Noted(u64, String);

    impl Drop for Noted {
        fn drop(&mut self) {
            println!("dropped {} {}", self.0, self.1);
        }
    }

    // Too large for registers.
    #[unsafe(no_mangle)]
    pub fn noted(number: u64) -> impl Send + 'static {
        Noted(number, format!("{number:#x}"))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn doubled(value: u8) -> impl Copy + Into<u32> {
        value * 2
    }
}

mod named {
    unsafe extern "C" {
        // The hidden types, as a caller in C would write them.
        pub safe fn widened(value: u16) -> u16;
        pub safe fn doubled(value: u8) -> u8;
    }
}

// The linker name promises one function that anybody may call.
#[cfg(inlined)]
#[deny(unused_attributes)]
#[inline]
#[unsafe(no_mangle)]
pub fn small() {}

fn main() {
    println!("{} {}", adder(3)(4), widened(6).into());
    println!("{} {}", named::widened(8), named::doubled(9));
    println!("{}", own::doubled(10).into());
    for part in Label("one-two").parts() {
        println!("{part}");
    }
    let make: fn(u64) -> _ = own::noted;
    let _kept = make(255);
    println!("made");
}
