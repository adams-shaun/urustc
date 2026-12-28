//! What runs before `main`: the functions whose addresses are in the section `.init_array`. A
//! number after the name gives the order, and those without one come last. A module has no
//! `.fini_array`.

use std::sync::atomic::{AtomicU32, Ordering};

static STEPS: AtomicU32 = AtomicU32::new(0);

/// Appends a digit.
fn step(digit: u32) {
    STEPS.store(STEPS.load(Ordering::Relaxed) * 10 + digit, Ordering::Relaxed);
}

extern "C" fn one() {
    step(1);
}

extern "C" fn two() {
    step(2);
}

extern "C" fn three() {
    step(3);
}

extern "C" fn four() {
    step(4);
}

/// One function.
#[used]
#[unsafe(link_section = ".init_array")]
static LAST: extern "C" fn() = four;

/// Two of them, which run in this order.
#[used]
#[unsafe(link_section = ".init_array.200")]
static TABLE: [extern "C" fn(); 2] = [two, three];

/// A value with the layout of a pointer.
#[repr(transparent)]
struct Entry(extern "C" fn());

#[used]
#[unsafe(link_section = ".init_array.101")]
static FIRST: Entry = Entry(one);

fn main() {
    println!("{}", STEPS.load(Ordering::Relaxed));
}
