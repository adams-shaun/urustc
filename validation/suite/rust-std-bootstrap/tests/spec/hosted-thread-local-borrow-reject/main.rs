//! The storage of a `#[thread_local]` static ends with its thread, so a
//! borrow of it is no `'static` one.
#![feature(thread_local)]

use std::cell::Cell;

#[thread_local]
static LEVEL: Cell<u32> = Cell::new(1);

fn inside() -> u32 {
    let level = &LEVEL;
    level.set(level.get() + 1);
    level.get()
}

fn forever<T: 'static>(kept: T) -> T {
    kept
}

fn main() {
    println!("{} {}", inside(), forever(&LEVEL).get());
}
