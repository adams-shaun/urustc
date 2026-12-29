//! Lengths, discriminants and const arguments whose functions use what the
//! constant machine of items can run: the value is the same wherever it is
//! needed, and so are the mistakes.
use std::any::TypeId;
use std::cell::Cell;
use std::ffi::CStr;
use std::fmt::Debug;
use std::mem::{size_of, size_of_val};
use std::panic::Location;

/// The declarations stand before all that their lengths depend on.
struct Frame {
    head: [u8; fibonacci(6)],
    tail: Tail<{ rotated() }>,
}

struct Tail<const N: usize>([u16; N]);

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
enum Port {
    Low = exchanged(2, 9) as u8,
    High = exchanged(90, 40) as u8,
}

static NAMES: [&str; names(b"ab\0")] = ["x"; 3];

const fn fibonacci(n: usize) -> usize {
    let (mut a, mut b) = (0, 1);
    let mut at = 0;
    while at < n {
        (a, b) = (b, a + b);
        at += 1;
    }
    a
}

const fn rotated() -> usize {
    let mut rows = [[1u8, 2], [3, 4], [5, 6]];
    rows.as_flattened_mut().rotate_left(3);
    let [first, .., [_, last]] = rows;
    first[0] as usize + last as usize
}

/// The larger of two values, by a detour through a cell and a record.
const fn exchanged(left: usize, right: usize) -> usize {
    let cell = Cell::new(left);
    let old = cell.replace(right);
    let mut pair = Pair { small: 0, large: 0 };
    if old < cell.get() {
        Pair {
            small: pair.small,
            large: pair.large,
        } = Pair {
            small: old,
            large: cell.get(),
        };
    } else {
        [pair.large, pair.small] = [old, cell.get()];
    }
    let Pair { small, large } = pair;
    if small > large { 0 } else { large }
}

struct Pair {
    small: usize,
    large: usize,
}

const fn names(text: &[u8]) -> usize {
    match CStr::from_bytes_with_nul(text) {
        Ok(name) => name.to_bytes_with_nul().len(),
        Err(_) => 0,
    }
}

const fn width(shown: &dyn Debug) -> usize {
    size_of_val(shown)
}

#[track_caller]
const fn line() -> usize {
    Location::caller().line() as usize
}

const fn kinds<A: 'static, B: 'static>() -> usize {
    let (_, _) = (TypeId::of::<A>(), TypeId::of::<B>());
    size_of::<A>() + size_of::<B>()
}

/// A block is a generic function's own only where it names its parameter.
fn buffer<T: Copy + Default>(value: T) -> [T; fibonacci(4)] {
    let mut all = [T::default(); fibonacci(4)];
    all[fibonacci(3)] = value;
    all
}

const EDGE: usize = fibonacci(9);

fn place(n: usize) -> &'static str {
    match n {
        EDGE => "edge",
        0..EDGE => "inside",
        _ => "outside",
    }
}

#[cfg(PANICS)]
struct Wrong(
    [u8; {
        let (a, b);
        (a, b) = (3, 4);
        assert!(a > b, "a is smaller");
        a
    }],
);

#[cfg(OVERFLOWS)]
struct Wrong(
    [u8; {
        let (mut a, mut b) = (3u8, 4u8);
        (a, b) = (b, a);
        (b - a) as usize
    }],
);

#[cfg(CALLS)]
struct Wrong(
    [u8; {
        let (a, b);
        (a, b) = (3, "4".to_string().len());
        a + b
    }],
);

#[cfg(CYCLE)]
struct Wrong(
    [u8; {
        let (a, b);
        (a, b) = (3, size_of::<Wrong>());
        a + b
    }],
);

#[cfg(PARAMETER)]
fn wrong<T>() -> usize {
    [0u8; {
        let (a, b);
        (a, b) = (3, size_of::<T>());
        a + b
    }]
        .len()
}

#[cfg(OUTSIDE)]
static OTHER: [u8; {
    let mut rows = [[1u8, 2], [3, 4]];
    rows.as_flattened_mut()[4] as usize
}] = [];

#[cfg(UNSUITED)]
const fn unsuited() -> [u8; fibonacci(5)] {
    [0; 4]
}

fn main() {
    let frame = Frame {
        head: [1; 8],
        tail: Tail([2; 7]),
    };
    println!("{} {}", frame.head.len(), frame.tail.0.len());
    println!(
        "{:?} {} {:?} {}",
        Port::Low,
        Port::Low as u8,
        Port::High,
        Port::High as u8
    );
    println!("{} {}", NAMES.len(), size_of::<[u8; names(b"a\0b\0")]>());
    println!("{:?}", buffer('x').map(|c| c as u32));
    println!(
        "{} {}",
        [0u8; width(&7u32)].len(),
        [0u8; kinds::<u16, Frame>()].len()
    );
    println!("{}", [(); line()].len());
    println!("{} {} {}", place(3), place(34), place(35));
}
