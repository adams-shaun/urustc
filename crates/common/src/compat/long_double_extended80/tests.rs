//! Every function against the x87 unit and the C library, bit by bit.
use super::{ExtendedFormat, INTEGER, LongDouble, SPECIAL};
use crate::compat::long_double as x87;
use std::ffi::CString;

/// Numbers that look random but are the same each time (xorshift).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Few or many bits, at the start, at the end, or all of them.
    fn bits(&mut self) -> u64 {
        let (value, shift) = (self.next(), self.next() % 64);
        match self.next() % 6 {
            0 => value >> shift,
            1 => value << shift,
            2 => (1 << shift) - 1,
            3 => !((1 << shift) - 1),
            4 => 1 << shift,
            _ => value,
        }
    }

    /// The exponents are close to each other, to a limit of a format, or any.
    fn value(&mut self) -> (u64, u16) {
        let near = (self.next() % 140) as u16;
        let exponent = match self.next() % 16 {
            0 => return (0, (self.next() as u16) & 0x8000),
            1 => 0,
            2 => near,
            3 => SPECIAL,
            4 => SPECIAL - 1 - near,
            5 => 16383 - 1022 - 70 + near,
            6 => 16383 - 126 - 70 + near,
            7 => 16383 + 1023 - 70 + near,
            8 => 16383 + 127 - 70 + near,
            9 => self.next() as u16 % SPECIAL,
            _ => 16383 - 70 + near,
        };
        let sign = (self.next() as u16) & 0x8000;
        let significand = match exponent {
            0 => self.bits() & !INTEGER,
            SPECIAL if self.next() % 2 == 0 => INTEGER,
            _ => self.bits() | INTEGER,
        };
        (significand, exponent | sign)
    }
}

fn pair((low, high): (u64, u16)) -> (LongDouble, x87::LongDouble) {
    (
        LongDouble::from_words(low, high),
        x87::LongDouble::from_words(low, high),
    )
}

macro_rules! agree {
    ($ours:expr, $theirs:expr, $($about:tt)*) => {
        let (ours, theirs) = ($ours.words(), $theirs.words());
        assert_eq!(ours, theirs, "{ours:x?} {theirs:x?}: {}", format!($($about)*));
    };
}

#[test]
fn arithmetic_is_that_of_the_processor() {
    let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
    for _ in 0..100_000 {
        let (left, right) = (numbers.value(), numbers.value());
        let ((a, x), (b, y)) = (pair(left), pair(right));
        agree!(
            a.add_extended(b),
            x.add_extended(y),
            "{left:x?} + {right:x?}"
        );
        agree!(
            a.sub_extended(b),
            x.sub_extended(y),
            "{left:x?} - {right:x?}"
        );
        agree!(
            a.mul_extended(b),
            x.mul_extended(y),
            "{left:x?} * {right:x?}"
        );
        agree!(
            a.div_extended(b),
            x.div_extended(y),
            "{left:x?} / {right:x?}"
        );
        agree!(
            a.copy_sign(b),
            x.copy_sign(y),
            "the sign of {right:x?} for {left:x?}"
        );
        assert_eq!(a.compare(b), x.compare(y), "{left:x?} and {right:x?}");
        // Between zeros and between NaNs the C libraries differ.
        if !(a.is_zero() && b.is_zero() || a.is_nan() || b.is_nan()) {
            agree!(
                a.maximum(b),
                x.maximum(y),
                "the greater of {left:x?} and {right:x?}"
            );
            agree!(
                a.minimum(b),
                x.minimum(y),
                "the lesser of {left:x?} and {right:x?}"
            );
        }
    }
}

/// A product of 128 bits whose first one is half of the least value, or less.
#[test]
fn a_product_can_lose_all_its_bits() {
    for exponent in 0..4 {
        for (first, second) in [
            (INTEGER, INTEGER),
            (u64::MAX, u64::MAX),
            (INTEGER, INTEGER | 1),
        ] {
            let ((a, x), (b, y)) = (pair((first, 1)), pair((second, 16383 - 66 + exponent)));
            agree!(
                a.mul_extended(b),
                x.mul_extended(y),
                "{first:x} * {second:x}, {exponent}"
            );
        }
    }
}

#[test]
fn a_value_is_converted_as_by_the_processor() {
    let mut numbers = Numbers(0xd1b5_4a32_d192_ed03);
    for _ in 0..100_000 {
        let words = numbers.value();
        let (a, x) = pair(words);
        assert_eq!(
            a.to_double().to_bits(),
            x.to_double().to_bits(),
            "{words:x?} as f64"
        );
        assert_eq!(
            a.to_float().to_bits(),
            x.to_float().to_bits(),
            "{words:x?} as f32"
        );
        assert_eq!(a.to_signed(), x.to_signed(), "{words:x?} as i64");
        agree!(a.trunc(), x.trunc(), "trunc {words:x?}");
        agree!(a.floor(), x.floor(), "floor {words:x?}");
        agree!(a.nearby_int(), x.nearby_int(), "nearbyint {words:x?}");
        agree!(a.abs(), x.abs(), "abs {words:x?}");
        agree!(a.negated(), x.negated(), "-{words:x?}");
        assert_eq!(a.is_infinite(), x.is_infinite(), "{words:x?}");
        assert_eq!(a.is_sign_negative(), x.is_sign_negative(), "{words:x?}");
        let (mut ours, mut theirs) = (0, 0);
        agree!(a.frexp(&mut ours), x.frexp(&mut theirs), "frexp {words:x?}");
        assert_eq!(ours, theirs, "the exponent of {words:x?}");
        for scale in [
            numbers.next() as i32 % 200,
            numbers.next() as i32 % 33000,
            i32::MAX,
            i32::MIN,
        ] {
            agree!(a.ldexp(scale), x.ldexp(scale), "ldexp {words:x?} {scale}");
        }
        let bits = numbers.bits();
        let (double, float) = (f64::from_bits(bits), f32::from_bits(bits as u32));
        agree!(
            LongDouble::from_double(double),
            x87::LongDouble::from_double(double),
            "{bits:x}"
        );
        agree!(
            LongDouble::from_float(float),
            x87::LongDouble::from_float(float),
            "{bits:x}"
        );
        agree!(
            LongDouble::from_unsigned(bits),
            x87::LongDouble::from_unsigned(bits),
            "{bits}"
        );
        agree!(
            LongDouble::from_signed(bits as i64),
            x87::LongDouble::from_signed(bits as i64),
            "{bits}"
        );
        assert_eq!(LongDouble::from_unsigned(bits).to_unsigned(), bits);
        let wide = i128::from(bits as i64) << 64 | i128::from(numbers.bits());
        agree!(
            LongDouble::from_signed128(wide),
            x87::LongDouble::from_signed128(wide),
            "{wide}"
        );
    }
}

#[test]
fn a_number_is_written_and_read_as_by_the_c_library() {
    let mut numbers = Numbers(0x2545_f491_4f6c_dd1d);
    let (mut ours, mut theirs) = ([0; 64], [0; 64]);
    for step in 0..1000 {
        let words = numbers.value();
        let (a, x) = pair(words);
        for (one, other) in [
            (ExtendedFormat::Decimal20, x87::ExtendedFormat::Decimal20),
            (ExtendedFormat::Decimal21, x87::ExtendedFormat::Decimal21),
        ] {
            let length = super::format_extended(&mut ours, a, one);
            let expected = x87::format_extended(&mut theirs, x, other);
            let texts = [&ours[..length], &theirs[..expected]].map(String::from_utf8_lossy);
            assert_eq!(texts[0], texts[1], "{words:x?}");
            assert_eq!(ours[length], 0);
            let text = CString::new(format!("{}, and more", texts[0])).unwrap();
            let (read, end) = super::scan_long_double(&text);
            let (known, length) = x87::scan_long_double(&text);
            agree!(read, known, "{text:?}");
            assert_eq!(end, length, "{text:?}");
        }
        let digits = step % 21 + 1;
        let length = super::format_extended_precision(&mut ours, a, digits);
        let expected = x87::format_extended_precision(&mut theirs, x, digits);
        let texts = [&ours[..length], &theirs[..expected]].map(String::from_utf8_lossy);
        assert_eq!(texts[0], texts[1], "{digits} digits of {words:x?}");
    }
    for text in [
        c"",
        c"x",
        c"  +1.5e3x",
        c"-0",
        c"-.5",
        c"1e",
        c"1e+",
        c"0x",
        c"0x.8p1",
        c"0x1.8p-3z",
        c"INF",
        c"-infinity",
        c"infinite",
        c"NaN",
        c"-nan",
        c"1e5000",
        c"-1e5000",
        c"1e-5000",
        c"3.6e-4951",
        c"1.18973149535723176503e+4932",
        c"0x1p16384",
        c"0x1.fffffffffffffffp16383",
        c"0x1.ffffffffffffffffp16383",
        c"18446744073709551617",
        c"1.0000000000000000000542101086242752217",
    ] {
        let (read, end) = super::scan_long_double(text);
        let (known, length) = x87::scan_long_double(text);
        agree!(read, known, "{text:?}");
        assert_eq!(end, length, "{text:?}");
    }
}

/// The library's sine may be the value next to the nearest one.
#[test]
fn a_sine_is_at_most_a_unit_from_that_of_the_c_library() {
    let mut numbers = Numbers(0x94d0_49bb_1331_11eb);
    let place =
        |(low, high): (u64, u16)| i128::from(high & SPECIAL) << 63 | i128::from(low << 1 >> 1);
    let (mut equal, mut all) = (0, 0);
    for step in 0..4000 {
        let words = numbers.value();
        let (a, x) = pair(words);
        // The reduction of a great value takes long.
        if a.is_special() || (a.unit() > 300 && step % 40 != 0) {
            continue;
        }
        let (ours, theirs) = (a.sin().words(), x.sin().words());
        assert_eq!(ours.1 >> 15, theirs.1 >> 15, "the sign of sin {words:x?}");
        let distance = (place(ours) - place(theirs)).abs();
        assert!(distance <= 1, "sin {words:x?}: {ours:x?} {theirs:x?}");
        equal += u32::from(distance == 0);
        all += 1;
    }
    assert!(equal * 10 > all * 9, "{equal} of {all} sines are the same");
}
