//! Attributes and lints of tools: the compiler knows the names of the tools
//! and leaves the rest of the path to them. A module or type of that name in
//! scope takes it away from the tool.

#![allow(clippy::needless_return, dead_code)]

#[rustfmt::skip]
fn table() -> [[u8; 2]; 2] {
    [[1, 2],
     [3, 4]]
}

/// Any path below a tool is the tool's.
#[clippy::some::thing(of = "its", own)]
#[rust_analyzer::anything]
struct Marked {
    #[rustfmt::skip]
    value: u8,
}

/// The module is in scope in its parent, and no further inside.
mod inner {
    mod rustfmt {
        pub fn count() -> u8 {
            5
        }
    }

    pub mod below {
        #[rustfmt::skip]
        pub fn count() -> u8 {
            super::rustfmt::count()
        }
    }
}

/// A macro is in another namespace.
macro_rules! miri {
    () => {
        6
    };
}

#[miri::anything]
fn from_macro() -> u8 {
    miri!()
}

#[cfg(module)]
mod module {
    mod rustfmt {}

    #[rustfmt::skip]
    fn skipped() {}
}

#[cfg(name)]
mod name {
    struct Clippy;
    use Clippy as clippy;

    #[clippy::msrv = "1.0"]
    fn checked() {}
}

/// The path names an attribute macro and a tool's attribute.
#[cfg(ambiguous)]
mod ambiguous {
    mod rustfmt {
        pub use std::prelude::v1::test as skip;
    }

    #[rustfmt::skip]
    fn skipped() {}
}

#[cfg_attr(lint, allow(unheard::of))]
fn lint() {}

fn main() {
    println!("{:?} {}", table(), Marked { value: 4 }.value);
    println!("{} {}", inner::below::count(), from_macro());
}
