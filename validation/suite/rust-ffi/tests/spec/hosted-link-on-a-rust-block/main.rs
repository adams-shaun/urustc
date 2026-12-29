#![deny(warnings)]
//! A block of the Rust ABI names what another Rust crate exports. A library
//! has no part in it.

#[unsafe(no_mangle)]
fn answer_of_the_crate() -> u32 {
    42
}

#[expect(unused_attributes)]
#[link(name = "c")]
#[link(name = "c", kind = "dylib")]
unsafe extern "Rust" {}

#[cfg(warned)]
#[link(name = "c")]
unsafe extern "Rust" {}

#[cfg(kind)]
#[allow(unused_attributes)]
#[link(name = "c", kind = "other")]
unsafe extern "Rust" {}

mod user {
    pub fn answer() -> u32 {
        super::imported::answer_of_the_crate()
    }
}

mod imported {
    #[expect(unused_attributes)]
    #[link(name = "c")]
    unsafe extern "Rust" {
        pub safe fn answer_of_the_crate() -> u32;
    }
}

fn main() {
    println!("{}", user::answer());
}
