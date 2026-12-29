//! Operations that always panic, on values that a constant's evaluation or
//! the arithmetic of floats makes known.
#![allow(dead_code)]

const fn count(to: u8) -> u8 {
    let mut n = 0;
    while n < to {
        n += 1;
    }
    n
}

const FULL: u8 = count(255);
const HALF: u8 = FULL / 2;
const WIDE: bool = count(3) == 4;
const RATIO: f32 = 2.5;

struct Table<const N: usize>;
impl<const N: usize> Table<N> {
    const LAST: usize = N * 2;
}

trait Limit {
    const MOST: u8 = count(255);
}
struct Bytes;
impl Limit for Bytes {}

// Called or not, and whatever its parameter is.
#[cfg(CALLED)]
fn called<T>() -> u8 {
    FULL + 1
}

fn main() {
    // Only the side that a computed condition takes is looked at.
    let shifted = if WIDE { 1u32 << 40 } else { 1u32 << 4 };
    println!("{shifted}");
    println!("{}", if FULL == 255 { FULL } else { FULL + 1 });
    // A float that is too big gives the greatest integer.
    let most = f32::MAX as u8;
    println!("{} {}", most - 1, (RATIO * 2.0) as i32 - 4);
    println!("{}", [1, 2, 3, 4, 5][Table::<2>::LAST]);
    // Here nothing is known: the program may be given arguments.
    let given = std::env::args().count() as u8;
    println!("{}", FULL - given.min(1));

    #[cfg(INDEXED)]
    println!("{}", [1, 2, 3][HALF as usize]);
    #[cfg(GENERIC)]
    println!("{}", [1, 2, 3][Table::<2>::LAST]);
    #[cfg(CHOSEN)]
    println!("{}", Bytes::MOST + 1);
    #[cfg(ROUNDED)]
    println!("{}", most + 1);
    #[cfg(DIVIDED)]
    println!("{}", 1 / ((RATIO * 2.0) as i32 - 5));
    #[cfg(SHIFTED)]
    println!("{}", given as u32 >> HALF);
    #[cfg(NESTED)]
    println!("{}", (|| FULL - HALF - HALF - 2)());
}
