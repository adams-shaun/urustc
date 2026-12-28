//! Since Rust 1.101 a safe function of any convention implements the callable
//! traits, as an item and as a pointer. The call through the trait uses
//! Rust's convention, and the function its own.

// Rust calls all of these: a slice need not have a counterpart in C.
#![allow(improper_ctypes_definitions)]

use std::fmt::Debug;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Big {
    count: u64,
    sum: f64,
    bytes: [u8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Pair {
    x: f32,
    y: i32,
}

extern "C" fn increment(value: i32) -> i32 {
    value + 1
}

extern "system" fn big(count: u64, pair: Pair) -> Big {
    let sum = f64::from(pair.x) + f64::from(pair.y);
    Big {
        count,
        sum,
        bytes: [count as u8; 24],
    }
}

extern "C-unwind" fn total(big: Big, text: &str) -> f64 {
    big.count as f64 + big.sum + f64::from(big.bytes[23]) + text.len() as f64
}

extern "C" fn element(list: &[u8], index: usize) -> &u8 {
    &list[index]
}

extern "C" fn width<T: Debug>(value: T) -> usize {
    format!("{value:?}").len()
}

unsafe extern "C" {
    safe fn abs(value: i32) -> i32;
}

fn call<R>(function: impl Fn(i32) -> R) -> R {
    function(-7)
}

fn call_once<A, R>(function: impl FnOnce(A) -> R, argument: A) -> R {
    function(argument)
}

fn pick(function: impl for<'a> Fn(&'a [u8], usize) -> &'a u8) -> u8 {
    *function(&[4, 5, 6], 1)
}

#[cfg(unsafe_function)]
unsafe extern "C" fn careful(value: i32) -> i32 {
    value
}

fn main() {
    println!("{} {}", call(increment), call(abs));
    let pointer: extern "C" fn(i32) -> i32 = increment;
    println!("{} {}", call(pointer), call(&pointer));
    let object: Box<dyn Fn(i32) -> i32> = Box::new(pointer);
    println!("{}", call(object));

    let combined = |count, x| total(big(count, Pair { x, y: 2 }), "four");
    println!("{}", combined(3, 0.5));
    let results: Vec<Big> = [1, 2]
        .into_iter()
        .zip([Pair { x: 1.0, y: 1 }; 2])
        .map(|(n, p)| big(n, p))
        .collect();
    println!(
        "{:?} {}",
        results[1],
        results[0] == big(1, Pair { x: 1.0, y: 1 })
    );
    println!("{} {}", pick(element), call_once(width, Some("x")));
    println!("{:?}", [3, -4].map(abs));

    #[cfg(unsafe_function)]
    call(careful);
    #[cfg(closure)]
    let _pointer: extern "C" fn(i32) -> i32 = |value| value;
    #[cfg(convention)]
    let _pointer: fn(i32) -> i32 = increment;
}
