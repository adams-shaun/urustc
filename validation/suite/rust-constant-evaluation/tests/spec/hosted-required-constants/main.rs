//! A body runs only when the constants that it names have values, also
//! those on paths that it does not take.

use sizes::first_or;

/// Some facts about `T`.
struct Facts<T>(T);

impl<T> Facts<T> {
    /// A type with bytes makes this an error.
    const EMPTY: usize = 1 / (size_of::<T>() == 0) as usize;
    const BYTES: usize = size_of::<T>();
}

struct Owner;

impl Owner {
    #[cfg(OWNED)]
    const COUNT: usize = 1 - size_of::<u16>();
    #[cfg(not(OWNED))]
    const COUNT: usize = 3 - size_of::<u16>();
}

const fn empty<T>(known: bool) -> usize {
    if known { Facts::<T>::EMPTY } else { 5 }
}

const fn matched<T>(kind: u8) -> usize {
    match kind {
        0 => Facts::<T>::EMPTY + Facts::<T>::BYTES,
        _ => 6,
    }
}

const fn owned(known: bool) -> usize {
    if known { Owner::COUNT } else { 7 }
}

/// Returns before the constant is named.
const fn returns<T>() -> usize {
    return 8;
    #[allow(unreachable_code)]
    Facts::<T>::EMPTY
}

/// Only names a function that needs a constant.
const fn calls<T>(called: bool) -> usize {
    if called { needs::<T>() } else { 9 }
}

const fn needs<T>() -> usize {
    const { assert!(size_of::<T>() == 0) }
    1
}

trait Ratio {
    const PARTS: usize;
    #[cfg(DEFAULT)]
    const SHARE: usize = 12 / Self::PARTS;
    /// Its other arm does not make the division right.
    #[cfg(DEFAULT)]
    const SAFE: usize = if Self::PARTS == 0 { 0 } else { Self::SHARE };
    #[cfg(not(DEFAULT))]
    const SAFE: usize = if Self::PARTS == 0 {
        0
    } else {
        12 / Self::PARTS
    };
}

impl Ratio for u8 {
    const PARTS: usize = 0;
}

impl Ratio for u16 {
    const PARTS: usize = 4;
}

#[cfg(CYCLE)]
const START: usize = if size_of::<u8>() == 1 { 1 } else { END };
#[cfg(CYCLE)]
const END: usize = START + 1;

const A: usize = empty::<()>(false);
const B: usize = matched::<[u8; 0]>(1);
static C: usize = empty::<()>(true);

#[cfg(PANIC)]
const D: usize = empty::<u8>(false);
#[cfg(LENGTH)]
struct E([u8; empty::<u8>(false)]);
#[cfg(MATCHED)]
const F: [(); matched::<u8>(1)] = [(); 6];
#[cfg(STATIC)]
static G: usize = matched::<u32>(1);

fn main() {
    println!("{A} {B} {C} {}", [0; empty::<()>(false)].len());
    println!("{} {}", [0; owned(false)].len(), returns::<u8>());
    const CALLS: usize = calls::<u8>(false);
    println!("{CALLS} {}", [0; calls::<u32>(false)].len());
    println!("{} {}", <u8 as Ratio>::SAFE, <u16 as Ratio>::SAFE);
    println!("{}", [0; first_or::<u8, 4>(false)].len());
    #[cfg(IMPORTED)]
    println!("{}", [0; first_or::<u8, 0>(false)].len());
    #[cfg(FUNCTION)]
    println!("{}", calls::<u8>(false));
}
