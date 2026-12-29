//! `return_address!` is where the function goes on that called this one.
#![feature(return_address)]
use std::arch::return_address;
use std::cell::Cell;
use std::hint::black_box;

#[inline(never)]
fn here(calls: &Cell<u32>) -> usize {
    calls.set(calls.get() + 1);
    return_address!() as usize
}

#[inline(never)]
fn twice(calls: &Cell<u32>) -> [usize; 2] {
    let first = here(calls);
    [first, here(calls)]
}

/// The frame does not matter: neither its size, nor that a call is before.
#[inline(never)]
fn large(calls: &Cell<u32>, numbers: [u64; 100]) -> (usize, u64) {
    let sum = black_box(numbers).iter().sum::<u64>();
    (here(calls).min(return_address!() as usize), sum)
}

fn main() {
    let calls = Cell::new(0);
    let [first, second] = twice(&calls);
    let (either, sum) = large(&calls, [7; 100]);
    if cfg!(target_family = "wasm") {
        // Functions have no addresses that a module can see.
        assert_eq!([first, second, either], [0; 3]);
    } else {
        let start = twice as fn(&Cell<u32>) -> [usize; 2] as usize;
        assert!(start < first && first < second && second < start + 200);
        assert_ne!(either, 0);
    }
    println!("{sum} {}", calls.get());
}
