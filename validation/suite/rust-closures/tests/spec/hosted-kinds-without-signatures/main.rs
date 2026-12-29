//! `F: FnOnce<A>` says how a closure is called although it doesn't say what
//! the closure gives.
#![feature(tuple_trait, unboxed_closures)]

use std::marker::Tuple;

fn once<A: Tuple, F: FnOnce<A>>(f: F) -> F {
    f
}

fn many<A: Tuple, F: FnMut<A>>(f: F) -> F {
    f
}

fn shared<A: Tuple, F: Fn<A>>(f: F) -> F {
    f
}

fn main() {
    // An `FnOnce` closure, whatever its body does.
    let kept = String::from("bread");
    let length = once(move || kept.len());
    println!("{}", length());
    #[cfg(again)]
    println!("{}", length());

    let mut sum = 0;
    let mut add = many(|| sum += 2);
    add();
    add();
    println!("{sum}");

    // An `FnMut` closure is called through `&mut` also when it changes nothing.
    let base = 5;
    #[cfg(not(shared))]
    let mut read = many(|| base + 1);
    #[cfg(shared)]
    let read = many(|| base + 1);
    println!("{}", read() + read());

    let word = String::from("soup");
    #[cfg(not(moves))]
    let look = shared(|| word.len());
    #[cfg(moves)]
    let look = shared(|| word);
    println!("{:?} {:?}", look(), look());
}
