//! Functions that run before `main`: a table of them is a static in
//! `.init_array`. The order is that of the sections' priorities.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static ORDER: AtomicU32 = AtomicU32::new(0);

fn note(digit: u32) {
    ORDER.store(ORDER.load(Relaxed) * 10 + digit, Relaxed);
}

extern "C" fn first() {
    note(1);
}

extern "C" fn second() {
    note(2);
}

extern "C" fn third() {
    note(3);
}

extern "C" fn last() {
    note(4);
}

#[used]
#[unsafe(link_section = ".init_array")]
static LAST: extern "C" fn() = last;

#[used]
#[unsafe(link_section = ".init_array.00300")]
static LATER: [extern "C" fn(); 2] = [second, third];

#[used]
#[unsafe(link_section = ".init_array.00200")]
static EARLY: Option<extern "C" fn()> = Some(first);

fn main() {
    println!("{}", ORDER.load(Relaxed));
}
