#![allow(ambiguous_glob_reexports, unused_imports)]

pub mod first {
    pub type Unit = u8;
    pub const LIMIT: u32 = 5;

    pub fn area(side: u32) -> u32 {
        side * side
    }

    pub fn sides_of_first() -> u32 {
        4
    }

    pub mod inner {
        pub fn name() -> &'static str {
            "first"
        }
    }
}

pub mod second {
    pub type Unit = u64;
    pub const LIMIT: u32 = 6;

    pub fn area(side: u32) -> u32 {
        side * 3
    }

    pub mod inner {
        pub fn name() -> &'static str {
            "second"
        }
    }
}

#[macro_export]
macro_rules! first_label {
    () => {
        "one"
    };
}

#[macro_export]
macro_rules! second_label {
    () => {
        "two"
    };
}

pub mod labels {
    pub use crate::first_label as label;
}

pub mod others {
    pub use crate::second_label as label;
}

pub use first::*;
pub use labels::*;
pub use others::*;
pub use second::*;
