#![doc = words::about!()]
#![deny(missing_docs, unreachable_pub, unused_crate_dependencies)]

mod shapes {
    /// Nothing can name this trait, but `use` it can.
    pub trait Area {
        /// The area.
        fn area(&self) -> u32;
    }

    /// Two globs and a `use` lead to this one.
    pub trait Edges {
        /// Their number.
        fn edges(&self) -> u32;
    }

    impl Area for (u32, u32) {
        fn area(&self) -> u32 {
            self.0 * self.1
        }
    }

    impl Edges for (u32, u32) {
        fn edges(&self) -> u32 {
            4
        }
    }

    #[cfg(unreachable)]
    pub trait Volume {}
}

mod unnamed {
    pub use super::shapes::Edges as _;
}

/// A glob brings the traits that have no name, too.
pub mod prelude {
    pub use super::shapes::Area as _;
    pub use super::unnamed::*;
}

#[cfg(private)]
mod closed {
    pub use super::shapes::Area as _;
}

#[doc = concat!("Doc", "umented", " by a call.")]
pub fn called() -> u32 {
    use prelude::*;
    (2, 3).area() + (2, 3).edges()
}

pub fn inside() -> &'static str {
    #![doc = "Documented in its body."]
    //! And again.
    "inside"
}

#[cfg(undocumented)]
pub fn undocumented() {
    // Documented by nothing but a comment.
}

#[cfg(absent)]
#[doc = absent!()]
pub fn absent() {}

fn main() {
    println!("{} {}", called(), inside());
}
