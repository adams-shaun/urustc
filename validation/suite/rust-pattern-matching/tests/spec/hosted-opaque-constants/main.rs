//! Constants of a type whose values lie in a range, as the number in a
//! `NonZero`, and raw pointers are opaque: each may be reached, whatever is
//! before it, and only a wildcard covers the rest.
#![deny(unreachable_patterns)]

use std::num::NonZero;
use std::time::Duration;

const ONE: NonZero<u8> = NonZero::new(1).unwrap();
const TWO: NonZero<u8> = NonZero::new(2).unwrap();
const ALSO_ONE: NonZero<u8> = NonZero::new(1).unwrap();
const NOTHING: Option<NonZero<u8>> = None;
const PAIR: (Option<NonZero<u8>>, bool) = (Some(ONE), true);

const SECOND: Duration = Duration::from_secs(1);
const MINUTE: Duration = Duration::from_secs(60);

const LEFT: &[*const u8] = &[1 as *const u8];
const RIGHT: &[*const u8] = &[2 as *const u8];
const ALSO_LEFT: &[*const u8] = &[1 as *const u8];

fn number(x: NonZero<u8>) -> u8 {
    match x {
        ONE => 1,
        TWO => 2,
        ALSO_ONE => 3,
        _ => 4,
    }
}

fn pair(x: (Option<NonZero<u8>>, bool)) -> u8 {
    match x {
        PAIR => 1,
        (NOTHING, true) => 2,
        (Some(ONE), true) => 3,
        (Some(_), true) => 4,
        (_, false) => 5,
    }
}

fn slice(x: &[NonZero<u8>]) -> u8 {
    match x {
        [] => 0,
        [ONE] => 1,
        [ONE, TWO] => 2,
        [ONE, ..] => 3,
        [.., TWO] => 4,
        _ => 5,
    }
}

fn time(x: Duration) -> &'static str {
    match x {
        SECOND => "second",
        MINUTE => "minute",
        _ => "time",
    }
}

fn pointers(x: &[*const u8]) -> u8 {
    match x {
        LEFT => 1,
        RIGHT => 2,
        ALSO_LEFT => 3,
        _ => 4,
    }
}

#[cfg(ONE)]
fn bad(x: NonZero<u8>) {
    match x {
        ONE => {}
    }
}
#[cfg(VALUE)]
fn bad(x: Option<NonZero<u8>>) {
    match x {
        Some(ONE) | Some(TWO) | None => {}
    }
}
#[cfg(ELEMENT)]
fn bad(x: &[NonZero<u8>]) {
    match x {
        [] | [ONE] | [_, _, ..] => {}
    }
}
#[cfg(AFTER)]
fn bad(x: NonZero<u8>) {
    match x {
        _ => {}
        ONE => {}
    }
}
#[cfg(IRREFUTABLE)]
fn bad(x: NonZero<u8>) {
    let ONE = x;
}

fn main() {
    let nine = NonZero::new(9).unwrap();
    println!("{} {} {}", number(ALSO_ONE), number(TWO), number(nine));
    println!("{} {}", pair(PAIR), pair((None, true)));
    println!("{} {}", pair((Some(nine), true)), pair((Some(ONE), false)));
    println!("{} {}", slice(&[ONE]), slice(&[ONE, TWO]));
    println!("{} {}", slice(&[ONE, ONE]), slice(&[nine, TWO]));
    println!("{} {}", slice(&[nine]), slice(&[]));
    println!("{} {}", time(SECOND), time(SECOND * 60));
    println!(
        "{} {} {}",
        pointers(ALSO_LEFT),
        pointers(RIGHT),
        pointers(&[])
    );
}
