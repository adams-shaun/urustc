//! A macro that writes attributes in front of an item it was given, which
//! has attributes of its own: the item has them all.
#![deny(warnings, missing_docs)]

use std::panic::Location;

/// Rust orders fields as it likes without `repr(C)`.
macro_rules! in_order {
    ($item:item) => {
        /// The fields stay as they are written.
        #[repr(C)]
        $item
    };
}

in_order! {
    #[derive(Clone, Copy)]
    pub struct Fields {
        /// One byte, then three of padding.
        pub first: u8,
        /// Four bytes.
        pub second: u32,
        /// One byte.
        #[cfg(not(hidden))]
        pub third: u8,
    }
}

macro_rules! wide {
    ($item:item) => {
        #[repr(u64)]
        #[derive(Debug, PartialEq)]
        $item
    };
}

wide! {
    #[derive(Clone, Copy)]
    enum Wide {
        /// The first.
        #[allow(unused)]
        One = 1,
        Two,
    }
}

macro_rules! traced {
    ($($item:item)*) => {
        $(
            #[track_caller]
            #[must_use]
            $item
        )*
    };
}

traced! {
    #[inline(never)]
    fn line() -> u32 {
        #![allow(unused_mut)]
        let mut at = Location::caller();
        at.line()
    }

    fn column() -> u32 {
        Location::caller().column()
    }
}

/// Attributes come from two macros and the item.
macro_rules! outer {
    ($item:item) => {
        traced! { #[cold] $item }
    };
}

outer! {
    #[inline(never)]
    fn both() -> u32 {
        Location::caller().line()
    }
}

macro_rules! absent {
    ($item:item) => {
        #[cfg(any())]
        $item
    };
}

absent! {
    #[inline]
    fn line() -> &'static str {
        "configured out"
    }
}

struct Counter(u32);

macro_rules! method {
    ($item:item) => {
        #[track_caller]
        $item
    };
}

impl Counter {
    method! {
        #[inline(never)]
        fn next(&mut self) -> (u32, u32) {
            self.0 += 1;
            (self.0, Location::caller().line())
        }
    }
}

fn main() {
    let start = Location::caller().line();
    #[cfg(unused)]
    line();
    #[cfg(debug)]
    println!(
        "{:?}",
        Fields {
            first: 1,
            second: 2,
            third: 3
        }
    );
    let fields = Fields {
        first: 1,
        second: 2,
        third: 3,
    };
    let copy = fields;
    println!("{} {}", size_of_val(&fields), copy.first + copy.third);
    println!("{} {:?} {}", size_of::<Wide>(), Wide::Two, fields.second);
    println!("{} {}", line() > start, column());
    println!("{}", both() > start);
    let mut counter = Counter(0);
    let (count, at) = counter.next();
    println!("{count} {}", at > start);
}
