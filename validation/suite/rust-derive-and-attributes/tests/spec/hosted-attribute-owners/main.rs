#![deny(warnings)]
//! Where an attribute may stand, and what one says that stands elsewhere.

/// Methods and closures are functions; so is the block that is a body.
struct Counter {
    count: u32,
}

impl Counter {
    #[must_use]
    fn next(&mut self) -> u32 {
        #![inline(always)]
        self.count += 1;
        self.count
    }
}

trait Shape {
    #[doc(alias = "surface")]
    const SIDES: u32;

    #[inline]
    fn sides(&self) -> u32 {
        Self::SIDES
    }
}

#[doc(alias("box", "square"))]
struct Tile;

impl Shape for Tile {
    const SIDES: u32 = 4;
}

// What a macro puts in a block is a member of it.
macro_rules! with {
    (#[$name:ident = $value:literal] $($item:item)*) => {
        $(#[$name = $value] $item)*
    };
}

extern "C" {
    with! {
        #[link_name = "abs"]
        fn absolute(value: i32) -> i32;
    }
    with! {
        #[link_name = "stdout"]
        #[allow(dead_code)]
        static OUTPUT: *const u8;
    }
    #[cfg(made)]
    with! {
        #[must_use = "it is"]
        static ERRORS: *const u8;
    }
}

// These have no effect, which the lints of their owner say.
#[expect(unused_attributes)]
#[macro_use]
struct Idle;

#[allow(unused_attributes)]
mod quiet {
    #[macro_use]
    #[automatically_derived]
    pub struct Hidden(pub u8);
}

#[expect(useless_deprecated)]
#[deprecated]
impl Clone for Idle {
    fn clone(&self) -> Idle {
        Idle
    }
}

#[cfg(inline)]
#[inline]
struct Inlined;

#[cfg(warned)]
#[macro_use]
struct Warned;

#[cfg(deprecated)]
#[deprecated]
impl Copy for Idle {}

#[cfg(alias)]
#[doc(alias = "a\tb")]
struct Tab;

#[cfg(same_name)]
#[doc(alias = "SameName")]
struct SameName;

#[cfg(inlining)]
#[doc(inline, no_inline)]
pub use std::mem::swap;

#[cfg(option)]
#[doc(hiden)]
struct Misspelled;

#[cfg(tool)]
mod tool {
    #![rustfmt::skip]
}

#[cfg(parameter)]
fn parameter(
    /** The value. */
    _value: u8,
) {
}

#[expect(unused_doc_comments)]
fn documented(value: u8) -> &'static str {
    /// A statement has no documentation.
    let name = match value {
        /// Nor has an arm.
        0 => "none",
        _ => "some",
    };
    name
}

fn main() {
    let mut counter = Counter { count: 1 };
    // A statement and a call's argument take attributes.
    #[allow(clippy::let_and_return)]
    let second = counter.next();
    let double = [
        #[inline]
        |x: u32| x * 2,
    ]
    .map(|double| double(second));
    println!("{second} {double:?} {}", Tile.sides());
    let _ = (Idle.clone(), quiet::Hidden(1).0);
    println!("{} {}", documented(0), documented(1));
    println!("{}", unsafe { absolute(-3) });
    #[cfg(expression)]
    let _ = #[allow(unused)]
    (second + 1);
    #[cfg(operand)]
    let _ = second
        + #[allow(unused)]
        1;
    #[cfg(comment)]
    /// Lost.
    println!();
}
