//! A length may name the type it is a part of, but not ask for its layout.
#![allow(dead_code)]

use std::mem::{align_of, size_of};

const WORD: usize = size_of::<usize>();

/// A pointer's size does not depend on what it points to.
struct Node {
    next: Option<Box<Node>>,
    links: [*const Node; size_of::<(&Node, &Node)>() / WORD],
    tail: [u8; align_of::<Vec<Node>>()],
}

struct Named {
    bytes: [u8; Named::LEN + Named::half()],
}

impl Named {
    const LEN: usize = 6;
    const fn half() -> usize {
        Self::LEN / 2
    }
}

struct First {
    second: [u16; size_of::<Second>()],
}

struct Second {
    first: *const First,
    bytes: [u8; size_of::<fn(First) -> Second>()],
}

trait Part {
    type Of;
}

impl Part for First {
    type Of = u32;
}

struct Parted([u8; size_of::<<First as Part>::Of>()]);

#[cfg(SIZE)]
struct Wrong {
    bytes: [u8; size_of::<Wrong>()],
    word: u64,
}

#[cfg(ALIGN)]
struct Wrong {
    bytes: [u8; align_of::<Wrong>()],
    word: u64,
}

#[cfg(CONSTANT)]
struct Wrong([u8; WRONG]);
#[cfg(CONSTANT)]
const WRONG: usize = size_of::<Wrong>();

#[cfg(FUNCTION)]
struct Wrong([u8; wrong::<Wrong>()]);
#[cfg(FUNCTION)]
const fn wrong<T>() -> usize {
    size_of::<T>() + 1
}

#[cfg(MUTUAL)]
struct Wrong([u8; size_of::<Other>()]);
#[cfg(MUTUAL)]
struct Other([u8; size_of::<Wrong>()]);

#[cfg(ENUM)]
enum Wrong {
    Bytes([u8; size_of::<Option<Wrong>>()]),
    Word(u64),
}

#[cfg(UNION)]
union Wrong {
    bytes: [u8; size_of::<Wrong>()],
    word: u64,
}

#[cfg(DROP)]
struct Wrong([u8; std::mem::needs_drop::<Wrong>() as usize]);

#[cfg(PROJECTED)]
struct Wrong([u8; size_of::<<Wrong as Part>::Of>()]);
#[cfg(PROJECTED)]
impl Part for Wrong {
    type Of = (u8, Wrong);
}

#[cfg(EMPTY)]
struct Wrong([u8; size_of::<[Wrong; 0]>()]);

#[cfg(INSTANCE)]
struct Wrong<T> {
    bytes: [u8; size_of::<Wrong<u8>>()],
    value: T,
}

fn main() {
    println!("{} {}", size_of::<Node>() / WORD, size_of::<Named>());
    println!(
        "{} {}",
        size_of::<First>() / WORD,
        size_of::<Second>() / WORD
    );
    println!("{}", size_of::<Parted>());
}
