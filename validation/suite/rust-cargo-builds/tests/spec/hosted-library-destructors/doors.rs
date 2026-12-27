//! A guard whose destructor does very little, and has no inline hint.

use std::sync::atomic::{AtomicU32, Ordering};

pub static INSIDE: AtomicU32 = AtomicU32::new(0);
/// The number of the last guard that left.
pub static LEFT: AtomicU32 = AtomicU32::new(0);

pub struct Guard {
    pub number: u32,
    pub loud: bool,
}

#[inline]
pub fn enter(number: u32, loud: bool) -> Guard {
    INSIDE.fetch_add(1, Ordering::Relaxed);
    Guard { number, loud }
}

impl Drop for Guard {
    fn drop(&mut self) {
        INSIDE.fetch_sub(1, Ordering::Relaxed);
        LEFT.store(self.number, Ordering::Relaxed);
        if self.loud {
            tell(self.number);
        }
    }
}

#[inline(never)]
fn tell(number: u32) {
    println!("{number} leaves {} behind", INSIDE.load(Ordering::Relaxed));
}
