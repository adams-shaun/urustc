//! Array lengths that depend on the discriminants of another crate's
//! enums: the numbers its declaration gives them, not their positions.

use scale::{Level, Offset, Step};
use std::cmp::Ordering;

const LEVEL: usize = Level::Middle as usize;
const LAST: usize = Level::High as usize;

const fn shifted(offset: Offset) -> usize {
    (offset as i8 + 10) as usize
}

const fn compared(order: Ordering) -> usize {
    (order as i32 + 2) as usize
}

const SIGN: i32 = (-7i32).signum();

struct Sized<const N: i8>;

impl<const N: i8> Sized<N> {
    fn number(&self) -> i8 {
        N
    }
}

fn main() {
    println!("{} {}", [0u8; LEVEL].len(), [0u8; LAST].len());
    println!(
        "{} {} {}",
        [0u8; shifted(Offset::Below)].len(),
        [0u8; shifted(Offset::Next)].len(),
        [0u8; shifted(Offset::Above)].len()
    );
    println!(
        "{} {} {}",
        [0u8; compared(Ordering::Less)].len(),
        [0u8; compared(Ordering::Equal)].len(),
        [0u8; compared(Ordering::Greater)].len()
    );
    println!(
        "{} {}",
        [0u8; (SIGN + 3) as usize].len(),
        Sized::<{ Offset::Below as i8 }>.number()
    );
    println!("{}", [0u8; Step::First as usize].len());
    println!(
        "{}",
        [0u8; {
            let order: Ordering = unsafe { std::mem::transmute(-1i8) };
            matches!(order, Ordering::Less) as usize
        }]
            .len()
    );
}
