//! A type of a program may implement the callable traits. The arguments of a
//! call select among several implementations, first by their number.

#![feature(fn_traits, tuple_trait, unboxed_closures)]

use std::marker::Tuple;

struct Scale(u32);

impl FnOnce<(u32,)> for Scale {
    type Output = u32;

    extern "rust-call" fn call_once(self, (value,): (u32,)) -> u32 {
        self.0 * value
    }
}

impl FnOnce<(&'static str,)> for Scale {
    type Output = String;

    extern "rust-call" fn call_once(self, (text,): (&'static str,)) -> String {
        text.repeat(self.0 as usize)
    }
}

impl FnOnce<(u32, u32)> for Scale {
    type Output = (u32, u32);

    extern "rust-call" fn call_once(self, (x, y): (u32, u32)) -> (u32, u32) {
        (self.0 * x, self.0 * y)
    }
}

/// Counts its calls, whatever the arguments are.
#[derive(Default)]
struct Counter {
    calls: u32,
}

impl<A: Tuple> FnOnce<A> for Counter {
    type Output = u32;

    extern "rust-call" fn call_once(mut self, arguments: A) -> u32 {
        self.call_mut(arguments)
    }
}

impl<A: Tuple> FnMut<A> for Counter {
    extern "rust-call" fn call_mut(&mut self, _: A) -> u32 {
        self.calls += 1;
        self.calls
    }
}

fn thrice(mut f: impl FnMut(&str) -> u32) -> u32 {
    f("a");
    f("b");
    f("c")
}

extern "rust-call" fn sum((x, y): (u32, u32)) -> u32 {
    x + y
}

#[cfg(selected)]
fn refused() -> String {
    Scale(2)(3u32)
}

#[cfg(count)]
fn refused() {
    Scale(2)(1, 2, 3);
}

#[cfg(open)]
fn refused() -> u32 {
    Scale(2)(Default::default())
}

#[cfg(input)]
extern "rust-call" fn refused(value: u32) -> u32 {
    value
}

#[cfg(inputs)]
extern "rust-call" fn refused(x: (u32,), y: (u32,)) -> u32 {
    x.0 + y.0
}

#[cfg(receiver)]
impl Scale {
    extern "rust-call" fn refused(self: Self, _: ()) {}
}

fn main() {
    println!("{} {}", Scale(3)(4u32), Scale(2)("ab"));
    println!("{:?}", Scale(5)(1, 2));

    let mut counter = Counter::default();
    counter();
    counter(1, "two");
    println!("{} {}", counter('3'), thrice(counter));

    let sum: extern "rust-call" fn((u32, u32)) -> u32 = sum;
    println!("{}", sum((2, 3)));
}
