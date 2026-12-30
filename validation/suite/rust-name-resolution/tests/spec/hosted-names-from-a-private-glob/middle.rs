#![crate_type = "lib"]
//! Takes all names of `shapes`, for itself only.
use shapes::*;

pub fn around(side: u32) -> u32 {
    SIDES as u32 * Square(side).0
}

pub mod inner {
    pub fn twice(side: u32) -> u32 {
        2 * super::area(&super::Square(side))
    }
}
