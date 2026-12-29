#![deny(unreachable_patterns)]

use std::num::{NonZeroI32, NonZeroU8};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Code(NonZeroU8);

impl Code {
    const HIGH: Code = Code::new(255);
    const NEXT: Code = Code::new(254);

    const fn new(code: u8) -> Code {
        match NonZeroU8::new(code) {
            Some(code) => Code(code),
            None => panic!("no code"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::HIGH => "high",
            Self::NEXT => "next",
            #[cfg(not(missing))]
            Code(_) => "other",
        }
    }
}

const SECOND: Duration = Duration::from_secs(1);
const MORE: Duration = Duration::from_millis(1500);
const PART: Duration = Duration::from_millis(5);

// `PART` differs from `ZERO` in its nanoseconds only.
fn length(time: Duration) -> u32 {
    match time {
        Duration::ZERO => 0,
        PART => 1,
        SECOND => 2,
        MORE => 3,
        _ => 4,
    }
}

const MINUS: NonZeroI32 = NonZeroI32::new(-3).unwrap();
const SAME: NonZeroI32 = NonZeroI32::new(-3).unwrap();

// Nothing is known of such a constant's value: the third arm is no
// unreachable one, although it never runs.
fn nested(value: Option<NonZeroI32>, flag: bool) -> u32 {
    match (value, flag) {
        (Some(MINUS), true) => 0,
        (Some(MINUS), false) => 1,
        (Some(SAME), _) => 2,
        #[cfg(not(nested))]
        (Some(_), _) => 3,
        (None, _) => 4,
    }
}

fn plain(value: u8) -> u32 {
    const ONE: u8 = 1;
    match value {
        1 => 0,
        #[cfg(twice)]
        ONE => 1,
        _ => u32::from(ONE) + 1,
    }
}

fn main() {
    for code in [255, 254, 1] {
        println!("{}", Code::new(code).name());
    }
    for millis in [0, 5, 1000, 1500, 1600] {
        print!("{} ", length(Duration::from_millis(millis)));
    }
    println!();
    for number in [-3, 7, 0] {
        let value = NonZeroI32::new(number);
        print!("{}{} ", nested(value, true), nested(value, false));
    }
    println!("{}{}", plain(1), plain(2));
}
