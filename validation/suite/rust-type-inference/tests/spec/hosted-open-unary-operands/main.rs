//! Since Rust 1.101 `-x` and `!x` accept an operand whose type is not known
//! yet. The operator becomes an obligation on `Neg` or `Not`, and its result
//! an associated type that stays open as long as the operand does.

use std::ops::{Neg, Not};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Meters(i32);

impl Neg for Meters {
    type Output = i64;

    fn neg(self) -> i64 {
        -i64::from(self.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Flags(u8);

impl Not for Flags {
    type Output = Flags;

    fn not(self) -> Flags {
        Flags(!self.0)
    }
}

fn some<T: Default>() -> T {
    T::default()
}

fn main() {
    let byte = Default::default();
    let inverse = !byte;
    let _: u8 = byte;
    println!("{inverse}");

    // The result is no `Meters`.
    let mut list = Vec::new();
    let result = -list.pop().unwrap_or_default();
    list.push(Meters(3));
    println!("{result} {list:?} {}", -list[0]);

    let flags = some();
    let inverse = !flags;
    let _: Flags = flags;
    println!("{inverse:?}");

    let mut seen = None;
    let mut invert = |value| {
        let inverse = !value;
        seen = Some(value);
        inverse
    };
    println!("{}", invert(true));
    println!("{seen:?}");

    let zero = some();
    let negative = -zero;
    let _: f64 = zero;
    println!("{negative:?} {}", negative.is_sign_negative());

    let truth = some();
    let same = !!truth;
    let _: bool = truth;
    println!("{same}");

    let negate = |value| -value;
    println!("{}", negate(4i8));

    #[cfg(undecided)]
    {
        let value = Default::default();
        let _result = !value;
    }
    #[cfg(unsigned)]
    {
        let value = Default::default();
        let _result = -value;
        let _: u32 = value;
    }
    #[cfg(text)]
    {
        let value = Default::default();
        let _result = -value;
        let _: &str = value;
    }
}
