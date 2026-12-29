#![deny(unsafe_code, unsafe_attr_outside_unsafe)]
#![deny(warnings)]
//! A crate that denies `unsafe_code` holds none but where it says so.

#[allow(unsafe_code)]
mod raw {
    pub unsafe trait Zeroed {}
    unsafe impl Zeroed for u32 {}

    pub fn zeroed<T: Zeroed>() -> T {
        unsafe { std::mem::zeroed() }
    }

    unsafe extern "C" {
        pub safe fn abs(value: i32) -> i32;
    }

    #[unsafe(no_mangle)]
    pub fn exported_name() -> u8 {
        4
    }
}

fn statement() -> u8 {
    #[expect(unsafe_code)]
    let value = unsafe { *&raw const VALUE };
    value
}

static VALUE: u8 = 3;

// Another crate's macro answers for its own code.
thread_local! {
    static LOCAL: std::cell::Cell<u8> = const { std::cell::Cell::new(5) };
}

#[cfg(block)]
const BLOCK: u32 = unsafe { std::mem::zeroed() };

#[cfg(function)]
pub unsafe fn function() {}

#[cfg(method)]
pub trait Method {
    unsafe fn method();
}

#[cfg(imp)]
unsafe impl raw::Zeroed for u8 {}

#[cfg(item)]
unsafe extern "C" {}

#[cfg(inner)]
pub fn inner() {
    #[allow(unsafe_code)]
    unsafe {
        std::hint::assert_unchecked(true)
    }
    unsafe { std::hint::assert_unchecked(true) }
}

macro_rules! own {
    () => {
        unsafe { std::hint::assert_unchecked(true) }
    };
}

#[allow(unsafe_code)]
fn expanded() {
    own!();
}

#[cfg(macros)]
pub fn expanded_again() {
    own!();
}

#[cfg(attribute)]
#[export_name = "attribute_name"]
pub fn attribute() {}

#[cfg(wrapped)]
#[unsafe(export_name = "wrapped_name")]
pub fn wrapped() {}

#[allow(unsafe_code)]
mod names {
    // Before edition 2024 the attribute may stand without its `unsafe`.
    #[allow(unsafe_attr_outside_unsafe)]
    #[no_mangle]
    pub fn early_name() -> u8 {
        6
    }

    #[cfg(bare)]
    #[no_mangle]
    pub fn bare_name() {}

    #[cfg(always)]
    #[naked]
    pub extern "C" fn always() {
        core::arch::naked_asm!("ret")
    }

    #[cfg(constant)]
    #[allow(dead_code)]
    #[unsafe(no_mangle)]
    pub const CONSTANT: u8 = 1;

    #[cfg(handler)]
    #[unsafe(no_mangle)]
    #[unsafe(export_name = "handler_name")]
    pub fn handler() {}
}

fn main() {
    expanded();
    println!("{} {}", raw::zeroed::<u32>(), raw::abs(-2));
    println!("{} {}", statement(), raw::exported_name());
    println!("{} {}", LOCAL.get(), names::early_name());
}
