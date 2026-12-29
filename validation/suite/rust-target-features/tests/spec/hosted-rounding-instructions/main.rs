//! With `sse4.1` rounding is one instruction. The results are those of the library's functions.
use std::hint::black_box;

macro_rules! all {
    ($name:ident, $type:ty, $bits:ty) => {
        #[inline]
        fn $name(x: $type) -> [$bits; 5] {
            [
                x.floor(),
                x.ceil(),
                x.trunc(),
                x.round_ties_even(),
                x.round(),
            ]
            .map(<$type>::to_bits)
        }
    };
}
all!(of_f32, f32, u32);
all!(of_f64, f64, u64);

#[target_feature(enable = "sse4.1")]
fn with(x: f64) -> ([u32; 5], [u64; 5]) {
    let narrow = x as f32;
    (
        [
            narrow.floor(),
            narrow.ceil(),
            narrow.trunc(),
            narrow.round_ties_even(),
            narrow.round(),
        ]
        .map(f32::to_bits),
        [
            x.floor(),
            x.ceil(),
            x.trunc(),
            x.round_ties_even(),
            x.round(),
        ]
        .map(f64::to_bits),
    )
}

fn main() {
    let tiny = f64::from_bits(1);
    let numbers = [
        0.0,
        -0.0,
        0.5,
        -0.5,
        1.5,
        2.5,
        -2.5,
        0.49999999999999994,
        -0.2,
        7.9,
        8388609.0,
        4503599627370497.5,
        -9007199254740993.0,
        1e300,
        tiny,
        -tiny,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    assert!(is_x86_feature_detected!("sse4.1"));
    for x in numbers.map(black_box) {
        // SAFETY: the processor has the feature.
        let with = unsafe { with(x) };
        assert_eq!(with, (of_f32(x as f32), of_f64(x)), "{x}");
    }
    let shown = with_text(black_box(-2.5)) + &with_text(black_box(-0.2));
    println!("{shown}");
}

fn with_text(x: f64) -> String {
    // SAFETY: the processor has the feature.
    let (_, wide) = unsafe { with(x) };
    wide.map(|bits| format!("{:?} ", f64::from_bits(bits)))
        .concat()
}
