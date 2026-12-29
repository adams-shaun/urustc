//! The order of a type's fields leaves room for an enum around it. The niche
//! goes to the start, or to the end where that leaves more room, and an array
//! of bytes goes with the words it is as large as.
#![allow(dead_code)]

use std::mem::offset_of;
use std::num::NonZero;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bytes {
    word: u32,
    byte: u8,
    array: [u8; 4],
}

struct Middle(NonZero<u16>, bool, u8);

struct Late {
    long: ([u8; 7], bool),
    short: (u8, u8, bool, u8),
}

// A packed struct has niches too.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(packed)]
struct Packed(u16, bool, u32);

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(packed(2))]
struct Half(u8, u32, char);

// The two bytes go first, so that their niche leaves four bytes together.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beside {
    Flags(Option<u8>, (bool, u16)),
    Pair([u16; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Many {
    First(u8, [u16; 3], Option<bool>),
    Second([u8; 6]),
    Third(u16, u32),
}

#[cfg(PACKED)]
const BAD: () = assert!(size_of::<Option<Packed>>() > size_of::<Packed>());
#[cfg(BESIDE)]
const BAD: () = assert!(size_of::<Beside>() > 6);

fn sizes<T>(name: &str) {
    let (one, two) = (size_of::<Option<T>>(), size_of::<Option<Option<T>>>());
    println!("{name} {} {one} {two}", size_of::<T>());
}

fn through<T: Copy + std::fmt::Debug + PartialEq>(values: &[T]) {
    let some: Vec<Option<Option<T>>> = values.iter().map(|&v| Some(Some(v))).collect();
    for (kept, value) in some.iter().zip(values) {
        assert!(*kept == Some(Some(*value)) && *kept != Some(None) && kept.is_some());
        println!("{value:?}");
    }
}

fn main() {
    sizes::<Bytes>("bytes");
    sizes::<Middle>("middle");
    sizes::<Late>("late");
    sizes::<Packed>("packed");
    sizes::<Half>("half");
    sizes::<Beside>("beside");
    sizes::<Many>("many");
    sizes::<(u16, Packed, bool)>("tuple");
    println!("{} {}", offset_of!(Bytes, array) % 4, offset_of!(Middle, 0));
    println!("{}", offset_of!(Late, long) > offset_of!(Late, short));
    let bytes = Bytes {
        word: 1,
        byte: 2,
        array: [3; 4],
    };
    through(&[bytes]);
    through(&[Packed(600, true, 70_000), Packed(0, false, 1)]);
    through(&[Half(1, 2, 'x')]);
    through(&[
        Beside::Flags(Some(1), (true, 2)),
        Beside::Flags(None, (false, 3)),
        Beside::Pair([4, 65_535]),
    ]);
    through(&[
        Many::First(1, [2; 3], None),
        Many::Second([4; 6]),
        Many::Third(5, 6),
    ]);
}
