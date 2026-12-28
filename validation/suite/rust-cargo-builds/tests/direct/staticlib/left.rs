//! One of two libraries for the same C program. Each has a private function,
//! a static, a text, a closure behind a pointer and the standard library, all
//! under names that the other one could have too.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: AtomicU32 = AtomicU32::new(0);

struct Noted(&'static str);

impl Drop for Noted {
    fn drop(&mut self) {
        CALLS.fetch_add(self.0.len() as u32, Ordering::Relaxed);
    }
}

fn steps(by: u32) -> BTreeMap<u32, Box<dyn Fn(u32) -> u32>> {
    let mut steps: BTreeMap<u32, Box<dyn Fn(u32) -> u32>> = BTreeMap::new();
    steps.insert(0, Box::new(move |n| n + by));
    steps.insert(1, Box::new(move |n| n * by));
    steps
}

#[unsafe(no_mangle)]
pub extern "C" fn left(n: u32) -> u32 {
    let _noted = Noted("left");
    steps(3).values().fold(n, |n, step| step(n))
}

#[unsafe(no_mangle)]
pub extern "C" fn left_calls() -> u32 {
    CALLS.load(Ordering::Relaxed)
}
