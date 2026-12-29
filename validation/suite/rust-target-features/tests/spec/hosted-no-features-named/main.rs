#![deny(warnings)]
#![allow(unused_attributes)]
//! `#[target_feature()]` names no feature. It is only worth a warning, but
//! its function has the attribute, which a safe method of a trait may not.

#[target_feature()]
fn plain(x: u32) -> u32 {
    x + 1
}

trait Count {
    fn count(&self) -> u32;

    #[cfg(required)]
    #[target_feature()]
    fn required(&self) -> u32 {
        1
    }
}

struct Two;

impl Count for Two {
    #[cfg(not(method))]
    fn count(&self) -> u32 {
        2
    }

    #[cfg(method)]
    #[target_feature()]
    fn count(&self) -> u32 {
        2
    }
}

#[cfg(named)]
#[target_feature(enable = "")]
fn named() {}

/// Nothing is asked of the callers.
fn main() {
    let call: fn(u32) -> u32 = plain;
    println!("{} {}", plain(1), call(Two.count()));
}
