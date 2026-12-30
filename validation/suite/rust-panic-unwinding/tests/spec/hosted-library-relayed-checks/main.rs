//! What a library's functions check before they pass their arguments on
//! holds in a program too. Every slice here is the front of a longer array,
//! so an index that is not checked would reach another element.

use std::panic::{AssertUnwindSafe, catch_unwind};

use checking::{Exchange, cell, passed_on};

/// Runs `body` on the first three of five numbers, and shows them all.
fn attempt(name: &str, body: impl FnOnce(&mut [u32])) {
    let mut numbers = [1, 2, 3, 4, 5];
    let result = catch_unwind(AssertUnwindSafe(|| body(&mut numbers[..3])));
    let result = if result.is_ok() { "done" } else { "panic" };
    println!("{name}: {result} {numbers:?}");
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        println!("{}", info.payload_as_str().unwrap_or("no text"));
    }));
    let end = std::env::args().count() + 3;

    attempt("swap", |s| s.swap(0, end - 2));
    attempt("swap", |s| s.swap(0, end));
    attempt("swap", |s| s.swap(end, 0));
    attempt("exchange", |s| s.exchange(0, end - 2));
    attempt("exchange", |s| s.exchange(0, end));
    attempt("exchange", |s| s.exchange(end, 0));
    attempt("first_of", |s| s[0] = s.first_of(end - 3) as u32);
    attempt("first_of", |s| s[0] = s.first_of(end) as u32);

    let rows = [[1, 2], [3, 4], [5, 6]];
    attempt("cell", |s| s[0] = cell(&rows[..2], end - 3, 1));
    attempt("cell", |s| s[0] = cell(&rows[..2], end - 2, 1));
    attempt("cell", |s| s[0] = cell(&rows[..2], 0, end - 2));
    attempt("passed_on", |s| s[0] = passed_on(&rows[..2], end - 3, 0));
    attempt("passed_on", |s| s[0] = passed_on(&rows[..2], end - 2, 0));
}
