//! Private functions, and the ways in which a client comes to need one. All
//! others are this library's own business.

use std::fmt;
use std::rc::Rc;

/// A generic body: the client compiles it, and calls `checked` from there.
pub fn largest<T: PartialOrd + Copy>(values: &[T]) -> T {
    let mut best = values[checked(0, values.len())];
    for &value in values {
        if value > best {
            best = value;
        }
    }
    best
}

#[inline(never)]
fn checked(at: usize, len: usize) -> usize {
    assert!(at < len, "nothing to choose from");
    at
}

/// An `#[inline]` body.
#[inline]
pub fn area(side: u32) -> u32 {
    squared(side) + 1
}

#[inline(never)]
fn squared(side: u32) -> u32 {
    side * side
}

/// A macro names a function that is public only for its sake.
#[macro_export]
macro_rules! shout {
    ($text:expr) => {
        $crate::hidden::upper($text)
    };
}

#[doc(hidden)]
pub mod hidden {
    pub fn upper(text: &str) -> String {
        super::each(text, |c| c.to_ascii_uppercase())
    }
}

fn each(text: &str, change: impl Fn(char) -> char) -> String {
    text.chars().map(change).collect()
}

/// Pointers in a constant and in a static.
pub const STEPS: [fn(u32) -> u32; 2] = [halved, stepped];
pub static LAST: fn(u32) -> u32 = squared;

#[inline(never)]
fn halved(n: u32) -> u32 {
    n / 2
}

#[inline(never)]
fn stepped(n: u32) -> u32 {
    n * 3 + 1
}

/// A private type behind an object and behind `impl Trait`.
struct Counter {
    left: u32,
    log: Rc<Log>,
}

struct Log(&'static str);

impl Drop for Log {
    fn drop(&mut self) {
        farewell(self.0);
    }
}

#[inline(never)]
fn farewell(name: &str) {
    println!("{name} is done");
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.left = lowered(self.left)?;
        Some(self.left)
    }
}

#[inline(never)]
fn lowered(n: u32) -> Option<u32> {
    n.checked_sub(1)
}

impl fmt::Display for Counter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} from {}", self.log.0, self.left)
    }
}

pub fn count(from: u32) -> impl Iterator<Item = u32> + fmt::Display {
    Counter {
        left: from,
        log: Rc::new(Log("count")),
    }
}

pub fn boxed(from: u32) -> Box<dyn Iterator<Item = u32>> {
    Box::new(Counter {
        left: from,
        log: Rc::new(Log("box")),
    })
}

/// A provided method calls a private function, for each type that takes it.
pub trait Named {
    fn name(&self) -> String;

    fn title(&self) -> String {
        framed(&self.name())
    }
}

#[inline(never)]
fn framed(name: &str) -> String {
    format!("[{name}]")
}

/// Only this function needs `longest` and `shorter`, so no client does.
#[inline(never)]
pub fn width(lines: &[&str]) -> usize {
    longest(lines, 0)
}

fn longest(lines: &[&str], least: usize) -> usize {
    match lines {
        [] => least,
        [line, rest @ ..] => longest(rest, if shorter(least, line) { line.len() } else { least }),
    }
}

fn shorter(least: usize, line: &str) -> bool {
    least < line.len()
}
