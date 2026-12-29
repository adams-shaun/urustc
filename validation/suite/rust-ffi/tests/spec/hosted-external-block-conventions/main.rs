#![deny(warnings)]
//! The convention of an external block, which counts without a function too.

extern "C" {
    fn abs(value: i32) -> i32;
}

extern "Rust" {}
extern "C-unwind" {}
extern "system" {}
#[cfg(target_arch = "x86_64")]
unsafe extern "efiapi" {}

mod raw {
    extern "C" {
        pub fn labs(value: std::ffi::c_long) -> std::ffi::c_long;
    }
}

#[cfg(unknown)]
extern "invalid" {}

#[cfg(small)]
extern "c" {}

#[cfg(empty)]
extern "" {}

#[cfg(other)]
extern "aapcs" {}

#[cfg(experimental)]
extern "vectorcall" {}

#[cfg(internal)]
extern "rust-call" {}

#[cfg(statics)]
extern "rust-intrinsic" {
    pub static VALUE: u8;
}

fn main() {
    println!("{} {}", unsafe { abs(-3) }, unsafe { raw::labs(-4) });
}
