//! The `const` methods of `f16` and `f128`, computed on their bits, and what
//! rustc's machine answers where a run may answer otherwise.
#![feature(f16, f128)]

macro_rules! rounded {
    ($($name:ident $ty:ident $value:expr;)*) => {$(
        const $name: [$ty; 6] = {
            let x: $ty = $value;
            [x.floor(), x.ceil(), x.trunc(), x.round(), x.round_ties_even(), x.fract()]
        };
    )*};
}

rounded! {
    HALF f16 2.5;
    SMALL f16 -0.4;
    LARGE f16 -1000.5;
    WIDE f128 -4503599627370497.5;
    TINY f128 1e-4900;
    EXACT f128 -7.0;
    ENDLESS f128 f128::NEG_INFINITY;
}

const SIGNS: [f128; 4] = [
    (-3.5f128).abs(),
    1.0f128.copysign(-0.0),
    (-9.0f128).signum(),
    f128::NAN.max(-1.0),
];
/// The product is not rounded before the sum.
const FUSED: [f16; 3] = [
    1.001f16.mul_add(1.001, -1.002),
    1.001 * 1.001 - 1.002,
    2.0f16.mul_add(65504.0, f16::NEG_INFINITY),
];
const LEFT: [f128; 3] = [7.5 % -2.0, -1e4000 % 3.0, 0.25 % f128::INFINITY];
const REST: [f16; 3] = [-7.5 % 2.0, -4.0 % 2.0, 65504.0 % 0.1];
/// Of two equal numbers the left one.
const ZEROS: [f32; 4] = [
    (-0.0f32).max(0.0),
    0.0f32.max(-0.0),
    (-0.0f32).min(0.0),
    0.0f32.min(-0.0),
];
const WIDE_ZEROS: [f16; 2] = [(-0.0f16).max(0.0), 0.0f16.min(-0.0)];

struct Lengths {
    rounded: [u8; 3.5f128.round() as usize],
    rest: [u8; (7.0f16 % 4.0) as usize],
}

const fn describe(x: f128) -> &'static str {
    match x % 2.0 {
        0.0 => "even",
        1.0 | -1.0 => "odd",
        _ => "no integer",
    }
}
const KINDS: [&str; 3] = [describe(1e30), describe(-7.0), describe(0.5)];

#[cfg(DIVIDES)]
const _: () = assert!(!(5.0f128 % 0.0).is_nan());

#[cfg(LENGTH)]
struct Wrong([u8; 0 - (2.5f16.ceil() as usize)]);

fn show(name: &str, values: impl IntoIterator<Item = u128>) {
    let values: Vec<String> = values.into_iter().map(|x| format!("{x:x}")).collect();
    println!("{name} {}", values.join(" "));
}

fn main() {
    show("half", HALF.map(|x| x.to_bits().into()));
    show("small", SMALL.map(|x| x.to_bits().into()));
    show("large", LARGE.map(|x| x.to_bits().into()));
    show("wide", WIDE.map(f128::to_bits));
    show("tiny", TINY.map(f128::to_bits));
    show("exact", EXACT.map(f128::to_bits));
    show("endless", ENDLESS.map(f128::to_bits));
    show("signs", SIGNS.map(f128::to_bits));
    show("fused", FUSED.map(|x| x.to_bits().into()));
    show("left", LEFT.map(f128::to_bits));
    show("rest", REST.map(|x| x.to_bits().into()));
    show("zeros", ZEROS.map(|x| x.to_bits().into()));
    show("zeros", WIDE_ZEROS.map(|x| x.to_bits().into()));
    let lengths = Lengths {
        rounded: [0; 4],
        rest: [0; 3],
    };
    println!("{} {} {KINDS:?}", lengths.rounded.len(), lengths.rest.len());
}
