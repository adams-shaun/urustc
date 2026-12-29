//! A length in a declaration can ask whether a type needs destruction. The
//! answer counts the `Drop` impls of the crate, wherever they stand.
use std::mem::{needs_drop, size_of};

/// A flag byte per value, but only for values that a table must destroy.
struct Table {
    names: [Name; 3],
    alive: [u8; flags::<Name>(3)],
    codes: [u16; 3],
    known: [u8; flags::<u16>(3)],
}

struct Name(Text);
struct Text(u8);

const fn flags<T>(slots: usize) -> usize {
    if needs_drop::<T>() { slots } else { 0 }
}

static HELD: [u8; 1 + needs_drop::<Held<u8>>() as usize] = [4, 5];
type Pairs = [u8; needs_drop::<(u8, Held<char>)>() as usize + needs_drop::<&Held<u8>>() as usize];

struct Held<T>(T);

impl<T> Drop for Held<T> {
    fn drop(&mut self) {}
}

trait Slot {
    const FLAGS: usize;
}

impl<T> Slot for T {
    const FLAGS: usize = flags::<T>(1);
}

type Row = (
    [u8; <Name as Slot>::FLAGS + 1],
    [u8; <u8 as Slot>::FLAGS + 1],
);

impl Drop for Text {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[cfg(SHORT)]
const _: [(); 0] = [(); flags::<Name>(1)];

#[cfg(GENERIC)]
const _: [(); 1] = [(); flags::<Option<&'static Held<u8>>>(1)];

fn main() {
    let table = Table {
        names: [Name(Text(1)), Name(Text(2)), Name(Text(3))],
        alive: [1; 3],
        codes: [7; 3],
        known: [],
    };
    println!(
        "{} {} {}",
        table.alive.len(),
        table.known.len(),
        table.codes[2]
    );
    println!("{:?} {} {}", HELD, size_of::<Pairs>(), size_of::<Row>());
    println!("{}", table.names[0].0.0);
}
