//! A constant's reference may not lead to memory that can change. For a value
//! of a type parameter that is known only by a `Freeze` bound.
#![feature(freeze)]
#![allow(dead_code)]

use std::cell::Cell;
use std::marker::Freeze;

struct Pair<T, U>(T, U);

trait Named<T: Freeze + 'static, U: 'static>: 'static {
    const VALUE: T;
    const REFERENCE: &'static T = &Self::VALUE;
    const TUPLE: &'static (T, u8) = &(Self::VALUE, 1);
    const PAIR: Pair<T, Option<&'static U>>;
    const PAIR_REFERENCE: &'static Pair<T, Option<&'static U>> = &Self::PAIR;

    #[cfg(OTHER)]
    const BAD: Pair<T, U>;
    #[cfg(OTHER)]
    const BAD_REFERENCE: &'static Pair<T, U> = &Self::BAD;
    #[cfg(CELL)]
    const BAD: Pair<T, Cell<u8>>;
    #[cfg(CELL)]
    const BAD_REFERENCE: &'static Pair<T, Cell<u8>> = &Self::BAD;
}

struct Numbers;

impl Named<u8, Cell<u8>> for Numbers {
    const VALUE: u8 = 5;
    const PAIR: Pair<u8, Option<&'static Cell<u8>>> = Pair(6, None);
    #[cfg(OTHER)]
    const BAD: Pair<u8, Cell<u8>> = Pair(6, Cell::new(1));
    #[cfg(CELL)]
    const BAD: Pair<u8, Cell<u8>> = Pair(6, Cell::new(1));
}

trait Zero: 'static {
    const ZERO: Self;
    #[cfg(NO_BOUND)]
    const REFERENCE: &'static Self = &Self::ZERO;
}

impl Zero for u8 {
    const ZERO: u8 = 0;
}

/// The bound of a supertrait holds too.
trait Constant: Freeze + Sized + 'static {
    const SELF: Self;
    const REFERENCE: &'static Self = &Self::SELF;
}

impl Constant for i8 {
    const SELF: i8 = -1;
}

struct Holder<T>(T);

impl<T: Freeze + Zero> Holder<T> {
    const ZEROS: &'static [T; 2] = &[T::ZERO, T::ZERO];
}

fn shared<T: Freeze + Zero>() -> &'static T {
    const { &T::ZERO }
}

#[cfg(IN_WRAPPER)]
fn wrapped<T: Zero>() -> &'static Option<T> {
    const { &Some(T::ZERO) }
}

fn main() {
    println!("{} {:?}", Numbers::REFERENCE, Numbers::TUPLE);
    println!("{}", Numbers::PAIR_REFERENCE.0);
    println!(
        "{} {:?} {}",
        i8::REFERENCE,
        Holder::<u8>::ZEROS,
        shared::<u8>()
    );
}
