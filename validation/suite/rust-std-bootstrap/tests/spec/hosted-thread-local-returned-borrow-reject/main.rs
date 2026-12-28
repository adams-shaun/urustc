//! The storage of a `#[thread_local]` static ends with its thread. A borrow
//! that a function returns for `'static` could reach another thread, or be
//! read after this one: rustc 1.101 accepts this program all the same.
#![feature(thread_local)]

use std::cell::Cell;

#[thread_local]
static LEVEL: Cell<u32> = Cell::new(1);

fn returned() -> &'static Cell<u32> {
    &LEVEL
}

fn main() {
    println!("{}", returned().get());
}
