//! A specializing impl inherits the items of the impl above it, whose type
//! parameters only an associated type fixes.

use copies::{Copies, Steps};

struct Halves(u32);

impl Iterator for Halves {
    type Item = &'static u16;

    fn next(&mut self) -> Option<&'static u16> {
        self.0 /= 2;
        (self.0 > 0).then_some(&1000)
    }
}

fn total<I: Iterator<Item = u16>>(items: I) -> u32 {
    items.map(u32::from).sum()
}

fn main() {
    let numbers = [3u8, 4, 5];
    let words = [String::from("one"), String::from("two")];
    println!(
        "{} {}",
        Copies(numbers.iter()).count(),
        Copies(words.iter()).count()
    );
    let first: Option<u8> = Copies(numbers.iter()).next();
    let word: Option<String> = Copies(words.iter()).next();
    println!("{first:?} {word:?} {}", total(Copies(Halves(9))));
    println!(
        "{} {}",
        Copies(numbers.iter()).ahead(),
        Copies(words.iter()).ahead()
    );
    #[cfg(owned_items)]
    println!("{}", Copies(numbers.into_iter()).count());
    #[cfg(counts_text)]
    let _: u8 = Copies(words.iter()).next().unwrap();
    #[cfg(not_default)]
    let _: Option<&u8> = Copies(numbers.iter()).next();
}
