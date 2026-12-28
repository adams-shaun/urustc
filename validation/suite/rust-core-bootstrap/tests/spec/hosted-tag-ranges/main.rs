//! The tag of an enum has the values its discriminants leave free, and no
//! others. They can lie between two discriminants, or run past the greatest
//! value of the tag to zero.
use std::hint::black_box;
use std::mem::{size_of, transmute};

/// A byte is always one of these: nothing is free.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
#[allow(dead_code)]
enum Byte {
    X00, X01, X02, X03, X04, X05, X06, X07,
    X08, X09, X0A, X0B, X0C, X0D, X0E, X0F,
    X10, X11, X12, X13, X14, X15, X16, X17,
    X18, X19, X1A, X1B, X1C, X1D, X1E, X1F,
    X20, X21, X22, X23, X24, X25, X26, X27,
    X28, X29, X2A, X2B, X2C, X2D, X2E, X2F,
    X30, X31, X32, X33, X34, X35, X36, X37,
    X38, X39, X3A, X3B, X3C, X3D, X3E, X3F,
    X40, X41, X42, X43, X44, X45, X46, X47,
    X48, X49, X4A, X4B, X4C, X4D, X4E, X4F,
    X50, X51, X52, X53, X54, X55, X56, X57,
    X58, X59, X5A, X5B, X5C, X5D, X5E, X5F,
    X60, X61, X62, X63, X64, X65, X66, X67,
    X68, X69, X6A, X6B, X6C, X6D, X6E, X6F,
    X70, X71, X72, X73, X74, X75, X76, X77,
    X78, X79, X7A, X7B, X7C, X7D, X7E, X7F,
    X80, X81, X82, X83, X84, X85, X86, X87,
    X88, X89, X8A, X8B, X8C, X8D, X8E, X8F,
    X90, X91, X92, X93, X94, X95, X96, X97,
    X98, X99, X9A, X9B, X9C, X9D, X9E, X9F,
    XA0, XA1, XA2, XA3, XA4, XA5, XA6, XA7,
    XA8, XA9, XAA, XAB, XAC, XAD, XAE, XAF,
    XB0, XB1, XB2, XB3, XB4, XB5, XB6, XB7,
    XB8, XB9, XBA, XBB, XBC, XBD, XBE, XBF,
    XC0, XC1, XC2, XC3, XC4, XC5, XC6, XC7,
    XC8, XC9, XCA, XCB, XCC, XCD, XCE, XCF,
    XD0, XD1, XD2, XD3, XD4, XD5, XD6, XD7,
    XD8, XD9, XDA, XDB, XDC, XDD, XDE, XDF,
    XE0, XE1, XE2, XE3, XE4, XE5, XE6, XE7,
    XE8, XE9, XEA, XEB, XEC, XED, XEE, XEF,
    XF0, XF1, XF2, XF3, XF4, XF5, XF6, XF7,
    XF8, XF9, XFA, XFB, XFC, XFD, XFE, XFF,
}

/// 2 to 254 are free, and neither 0 nor 1.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ends {
    Low = 1,
    High = 255,
}

/// -128 to -4 are free, and so are 0 to 127.
#[repr(i8)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Below {
    Least = -3,
    Most = -1,
}

/// Only 0 and 65535 are free, side by side past the greatest value.
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Middle {
    First = 1,
    Half = 32767,
    Last = 65534,
}

/// The payload's tag tells these apart.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Start,
    Go(Below),
    Turn,
    Stop,
}

const PLAN: [Step; 4] = [Step::Start, Step::Go(Below::Most), Step::Turn, Step::Stop];

const fn name(step: Step) -> &'static str {
    match step {
        Step::Start => "start",
        Step::Go(Below::Least) => "go least",
        Step::Go(Below::Most) => "go most",
        Step::Turn => "turn",
        Step::Stop => "stop",
    }
}

const NAMES: [&str; 4] = [name(PLAN[0]), name(PLAN[1]), name(PLAN[2]), name(PLAN[3])];

fn check<T: Copy + PartialEq>(name: &str, values: &[T]) {
    let mut wrong = 0;
    for &value in values {
        let nested = black_box(Some(Some(value)));
        wrong += u32::from(nested != Some(Some(value)) || nested.flatten().is_none());
        let result = black_box(Ok::<T, ()>(value));
        wrong += u32::from(result.is_err());
    }
    let none = black_box([None, Some(None::<T>)]);
    wrong += u32::from(none[0].is_some() || none[1].is_none() || none[1].flatten().is_some());
    println!(
        "{name}: {} {} {}, {wrong} wrong",
        size_of::<T>(),
        size_of::<Option<T>>(),
        size_of::<Option<Option<T>>>()
    );
}

fn main() {
    let bytes: Vec<Byte> = (0..=255u8)
        .map(|bits| unsafe { transmute::<u8, Byte>(bits) })
        .collect();
    check("byte", &bytes);
    check("ends", &[Ends::Low, Ends::High]);
    check("below", &[Below::Least, Below::Most]);
    check("middle", &[Middle::First, Middle::Half, Middle::Last]);
    println!(
        "{:?} {:?}",
        bytes[0xA0],
        bytes.iter().map(|&b| b as u32).sum::<u32>()
    );

    println!("{} {NAMES:?}", size_of::<Step>());
    for step in black_box(PLAN) {
        print!("{step:?} is {}; ", name(step));
    }
    println!("{:?}", black_box(None::<Step>));
}
