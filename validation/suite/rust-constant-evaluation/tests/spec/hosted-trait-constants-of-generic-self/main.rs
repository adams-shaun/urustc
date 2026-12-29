//! A repeat count in an impl may use a trait's constant for the generic
//! `Self`. The impl gives its value, under the bounds of the function.
#![allow(dead_code, const_evaluatable_unchecked)]

use std::fmt::Debug;

trait Sized3 {
    const LEN: usize = 4;
    const TWICE: usize = Self::LEN * 2;
    const NONE_GIVEN: usize;

    fn lengths(&self) -> (usize, usize);
}

struct Holder<T>(T);

impl<T: Debug> Sized3 for Holder<T> {
    const LEN: usize = 3;
    const NONE_GIVEN: usize = 1;

    fn lengths(&self) -> (usize, usize) {
        let own = [0u8; Self::LEN];
        let more = [0u8; Self::TWICE + 1];
        println!("{:?}", self.0);
        (own.len(), more.len())
    }
}

const fn count<T: Copy>() -> usize {
    5
}

impl<T: Copy> Holder<T> {
    const SAME: usize = count::<T>();

    fn inherent(&self) -> usize {
        [1u8; Self::SAME].len()
    }
}

impl<T: Debug + Copy> Holder<T> {
    fn both(&self) -> usize {
        [1u8; <Self as Sized3>::LEN].len() + [1u8; Self::SAME].len()
    }
}

impl<T> Holder<T> {
    // What a bound promises is known only for a type without parameters.
    #[cfg(ASSUMED)]
    fn assumed(&self) -> usize
    where
        Self: Sized3,
    {
        [1u8; <Self as Sized3>::LEN].len()
    }

    #[cfg(BOUND)]
    fn unbounded(&self) -> usize {
        [1u8; <Self as Sized3>::LEN].len()
    }
}

#[cfg(DEFAULT_MISSING)]
impl<T> Sized3 for (T,) {
    fn lengths(&self) -> (usize, usize) {
        ([1u8; Self::NONE_GIVEN].len(), 0)
    }
}

#[cfg(ASSUMED_MEMBER)]
trait More: Sized3 {
    fn more(&self) -> usize {
        [1u8; Self::LEN].len()
    }
}

fn main() {
    let holder = Holder('x');
    println!("{:?}", holder.lengths());
    println!("{} {}", holder.inherent(), holder.both());
}
