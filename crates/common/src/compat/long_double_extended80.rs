//! The `long double` of x86-64 in software, for a host without that format: C's
//! type is a double on an Arm Mac. A value is its 80 bits, and every result is
//! rounded once, to the nearest value with ties to the even one, as the x87
//! unit does.

use super::host_float;
use crate::interchange_float_h::{ScanInterchangeValue, kExtended80};
use std::cmp::Ordering;
use std::ffi::{CStr, c_int};
use std::io::Write;

#[path = "long_double_extended80/sine.rs"]
mod sine;

const BIAS: i32 = 16383;
/// The exponent of the last bit of the smallest values.
const LOWEST: i32 = 1 - BIAS - 63;
/// The exponent field of infinities and NaNs.
const SPECIAL: u16 = 0x7fff;
const SIGN: u16 = 0x8000;
/// The first bit of a significand, which this format stores.
const INTEGER: u64 = 1 << 63;
const QUIET: u64 = 1 << 62;

#[derive(Clone, Copy, Debug)]
pub struct LongDouble {
    significand: u64,
    sign_exponent: u16,
}

/// `magnitude * 2^exponent` as a significand of at most `precision` bits, whose
/// last one stands for 2 to the second result, at least `lowest`.
fn rounded(magnitude: u128, exponent: i32, precision: i32, lowest: i32) -> (u128, i32) {
    let length = 128 - magnitude.leading_zeros() as i32;
    let mut unit = (exponent + length - precision).max(lowest);
    let mut significand = match unit - exponent {
        shift @ ..=0 => magnitude << -shift,
        shift @ 1..=128 => {
            let half = 1 << (shift - 1);
            let kept = magnitude.checked_shr(shift as u32).unwrap_or(0);
            let rest = magnitude & (half | (half - 1));
            kept + u128::from(rest > half || (rest == half && kept & 1 != 0))
        }
        _ => 0,
    };
    if significand >> precision != 0 {
        significand >>= 1;
        unit += 1;
    }
    (significand, unit)
}

/// `value >> shift`, whose last bit also tells whether others were lost.
fn shifted(value: u128, shift: i32) -> u128 {
    match shift {
        0 => value,
        1..=127 => value >> shift | u128::from(value << (128 - shift) != 0),
        _ => u128::from(value != 0),
    }
}

impl LongDouble {
    pub const PRECISION: u32 = 64;
    pub const ZERO: Self = Self::from_words(0, 0);
    pub const MIN_POSITIVE: Self = Self::from_words(INTEGER, 1);
    pub const TWO_TO_64: Self = Self::from_words(INTEGER, BIAS as u16 + 64);
    /// The NaN of an operation without a result.
    const INDEFINITE: Self = Self::from_words(INTEGER | QUIET, SIGN | SPECIAL);

    pub const fn from_words(significand: u64, sign_exponent: u16) -> Self {
        Self {
            significand,
            sign_exponent,
        }
    }

    pub const fn words(self) -> (u64, u16) {
        (self.significand, self.sign_exponent)
    }

    pub fn from_raw_words(low: u64, high: u64) -> Self {
        Self::from_words(low, high as u16)
    }

    pub fn raw_words(self) -> (u64, u64) {
        (self.significand, u64::from(self.sign_exponent))
    }

    pub fn infinity(negative: bool) -> Self {
        Self::from_words(INTEGER, SPECIAL).with_sign(negative)
    }

    pub fn is_sign_negative(self) -> bool {
        self.sign_exponent & SIGN != 0
    }

    fn with_sign(self, negative: bool) -> Self {
        let sign = if negative { SIGN } else { 0 };
        Self::from_words(self.significand, self.sign_exponent & !SIGN | sign)
    }

    pub fn abs(self) -> Self {
        self.with_sign(false)
    }

    pub fn negated(self) -> Self {
        self.with_sign(!self.is_sign_negative())
    }

    pub fn copy_sign(self, sign: Self) -> Self {
        self.with_sign(sign.is_sign_negative())
    }

    fn is_special(self) -> bool {
        self.sign_exponent & SPECIAL == SPECIAL
    }

    fn is_nan(self) -> bool {
        self.is_special() && self.significand << 1 != 0
    }

    pub fn is_infinite(self) -> bool {
        self.is_special() && !self.is_nan()
    }

    fn is_zero(self) -> bool {
        self.significand == 0 && !self.is_special()
    }

    fn quiet(self) -> Self {
        Self::from_words(self.significand | QUIET, self.sign_exponent)
    }

    /// The NaN that an operation passes on. Of two it is the one with the
    /// greater significand, then the positive one.
    fn passed_on(self, other: Self) -> Self {
        match (self.is_nan(), other.is_nan()) {
            (true, false) => self,
            (false, _) => other,
            _ => match self.significand.cmp(&other.significand) {
                Ordering::Greater => self,
                Ordering::Less => other,
                Ordering::Equal => {
                    self.with_sign(self.is_sign_negative() && other.is_sign_negative())
                }
            },
        }
        .quiet()
    }

    /// The exponent of a finite value's last bit.
    fn unit(self) -> i32 {
        i32::from(self.sign_exponent & SPECIAL).max(1) - BIAS - 63
    }

    fn round(negative: bool, magnitude: u128, exponent: i32) -> Self {
        let (significand, unit) = rounded(magnitude, exponent, 64, LOWEST);
        let significand = significand as u64;
        let biased = if significand & INTEGER != 0 {
            unit + 63 + BIAS
        } else {
            0
        };
        if biased >= i32::from(SPECIAL) {
            return Self::infinity(negative);
        }
        Self::from_words(significand, biased as u16).with_sign(negative)
    }

    /// A value of a narrower format, from its bits.
    fn widened(bits: u64, format: &Narrow) -> Self {
        let negative = bits >> format.sign() != 0;
        let exponent = bits >> format.fraction & format.special();
        let fraction = bits & ((1 << format.fraction) - 1);
        if exponent == format.special() {
            let payload = fraction << (63 - format.fraction);
            let value = Self::from_words(INTEGER | payload, SPECIAL).with_sign(negative);
            return if payload != 0 { value.quiet() } else { value };
        }
        let hidden = u64::from(exponent != 0) << format.fraction;
        let unit = format.lowest() + exponent.max(1) as i32 - 1;
        Self::round(negative, u128::from(fraction | hidden), unit)
    }

    /// The bits of this value in a narrower format.
    fn narrowed(self, format: &Narrow) -> u64 {
        let sign = u64::from(self.is_sign_negative()) << format.sign();
        let infinity = format.special() << format.fraction;
        if self.is_nan() {
            return sign | infinity | self.quiet().significand << 1 >> (64 - format.fraction);
        }
        if self.is_special() {
            return sign | infinity;
        }
        let (significand, unit) = rounded(
            u128::from(self.significand),
            self.unit(),
            format.fraction as i32 + 1,
            format.lowest(),
        );
        // The first bit of a normal value is not stored, but adds one to the
        // exponent.
        let significand = significand as u64;
        let exponent = (unit - format.lowest()) as u64;
        if exponent + (significand >> format.fraction) >= format.special() {
            return sign | infinity;
        }
        sign | ((exponent << format.fraction) + significand)
    }

    pub fn from_float(value: f32) -> Self {
        Self::widened(u64::from(value.to_bits()), &SINGLE)
    }

    pub fn from_double(value: f64) -> Self {
        Self::widened(value.to_bits(), &DOUBLE)
    }

    pub fn to_float(self) -> f32 {
        f32::from_bits(self.narrowed(&SINGLE) as u32)
    }

    pub fn to_double(self) -> f64 {
        f64::from_bits(self.narrowed(&DOUBLE))
    }

    pub fn from_unsigned(value: u64) -> Self {
        Self::round(false, u128::from(value), 0)
    }

    pub fn from_signed(value: i64) -> Self {
        Self::from_signed128(i128::from(value))
    }

    pub fn from_signed128(value: i128) -> Self {
        Self::round(value < 0, value.unsigned_abs(), 0)
    }

    /// The integer below the magnitude, and how the rest compares with a half.
    /// A value without a rest gives none.
    fn split(self) -> (u128, Option<Ordering>) {
        let significand = u128::from(self.significand);
        let shift = -self.unit();
        if shift <= 0 {
            return (significand << (-shift).min(64), None);
        }
        let shift = shift.min(65);
        let rest = significand & ((1 << shift) - 1);
        let half = (rest != 0).then(|| rest.cmp(&(1 << (shift - 1))));
        (significand >> shift, half)
    }

    /// The conversion of C, which cuts off a fraction. What does not fit is the
    /// least number, as the processor gives.
    pub fn to_signed(self) -> i64 {
        let limit = Self::from_unsigned(1 << 63);
        if self.abs().compare(limit) != Some(Ordering::Less) {
            return i64::MIN;
        }
        let magnitude = self.split().0 as i64;
        if self.is_sign_negative() {
            -magnitude
        } else {
            magnitude
        }
    }

    /// The conversion of C, for a value that a `u64` can hold.
    pub fn to_unsigned(self) -> u64 {
        self.split().0 as u64
    }

    /// `self` as an integer: the one below the magnitude, or the next if `up`
    /// says so of the sign, that integer and the rest.
    fn integral(self, up: impl Fn(bool, u128, Ordering) -> bool) -> Self {
        if self.is_special() {
            return if self.is_nan() { self.quiet() } else { self };
        }
        let (below, rest) = self.split();
        let Some(rest) = rest else { return self };
        let negative = self.is_sign_negative();
        let next = u128::from(up(negative, below, rest));
        Self::round(negative, below + next, 0)
    }

    pub fn trunc(self) -> Self {
        self.integral(|_, _, _| false)
    }

    pub fn floor(self) -> Self {
        self.integral(|negative, _, _| negative)
    }

    pub fn nearby_int(self) -> Self {
        self.integral(|_, below, rest| {
            rest == Ordering::Greater || (rest == Ordering::Equal && below & 1 != 0)
        })
    }

    /// A fraction of at least a half and below one, and the power of two that
    /// belongs to it.
    pub fn frexp(self, exponent: &mut i32) -> Self {
        *exponent = 0;
        if self.is_special() || self.is_zero() {
            return if self.is_nan() { self.quiet() } else { self };
        }
        let length = 64 - self.significand.leading_zeros() as i32;
        *exponent = self.unit() + length;
        Self::round(
            self.is_sign_negative(),
            u128::from(self.significand),
            -length,
        )
    }

    pub fn ldexp(self, exponent: i32) -> Self {
        if self.is_special() {
            return if self.is_nan() { self.quiet() } else { self };
        }
        // Farther than from the least value to the greatest.
        let exponent = exponent.clamp(-40000, 40000);
        Self::round(
            self.is_sign_negative(),
            u128::from(self.significand),
            self.unit() + exponent,
        )
    }

    pub fn compare(self, other: Self) -> Option<Ordering> {
        if self.is_nan() || other.is_nan() {
            return None;
        }
        let signed = |value: Self| {
            let place = (i128::from(value.unit()) - i128::from(LOWEST)) << 64;
            let magnitude = if value.is_zero() {
                0
            } else {
                place | i128::from(value.significand)
            };
            if value.is_sign_negative() {
                -magnitude
            } else {
                magnitude
            }
        };
        Some(signed(self).cmp(&signed(other)))
    }

    /// The greater value, or the one that is a number.
    pub fn maximum(self, other: Self) -> Self {
        match self.compare(other) {
            Some(Ordering::Less) => other,
            None if self.is_nan() && !other.is_nan() => other,
            None if self.is_nan() => self.passed_on(other),
            _ => self,
        }
    }

    pub fn minimum(self, other: Self) -> Self {
        match self.compare(other) {
            Some(Ordering::Greater) => other,
            None if self.is_nan() && !other.is_nan() => other,
            None if self.is_nan() => self.passed_on(other),
            _ => self,
        }
    }

    pub fn sin(self) -> Self {
        sine::sine(self)
    }

    pub fn add_extended(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return self.passed_on(other);
        }
        let same_sign = self.is_sign_negative() == other.is_sign_negative();
        if self.is_special() || other.is_special() {
            return match (self.is_special(), other.is_special()) {
                (true, true) if !same_sign => Self::INDEFINITE,
                (true, _) => self,
                _ => other,
            };
        }
        let (high, low) = if self.unit() >= other.unit() {
            (self, other)
        } else {
            (other, self)
        };
        // A bit is left for the sum, and 62 for what is lost of the lower one.
        let a = u128::from(high.significand) << 62;
        let b = shifted(u128::from(low.significand) << 62, high.unit() - low.unit());
        let (negative, magnitude) = match a.cmp(&b) {
            _ if same_sign => (self.is_sign_negative(), a + b),
            Ordering::Greater => (high.is_sign_negative(), a - b),
            Ordering::Less => (low.is_sign_negative(), b - a),
            Ordering::Equal => (false, 0),
        };
        Self::round(negative, magnitude, high.unit() - 62)
    }

    pub fn sub_extended(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return self.passed_on(other);
        }
        self.add_extended(other.negated())
    }

    pub fn mul_extended(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return self.passed_on(other);
        }
        let negative = self.is_sign_negative() != other.is_sign_negative();
        if self.is_special() || other.is_special() {
            return if self.is_zero() || other.is_zero() {
                Self::INDEFINITE
            } else {
                Self::infinity(negative)
            };
        }
        Self::round(
            negative,
            u128::from(self.significand) * u128::from(other.significand),
            self.unit() + other.unit(),
        )
    }

    pub fn div_extended(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return self.passed_on(other);
        }
        let negative = self.is_sign_negative() != other.is_sign_negative();
        if (self.is_special() && other.is_special()) || (self.is_zero() && other.is_zero()) {
            return Self::INDEFINITE;
        }
        if self.is_special() || other.is_zero() {
            return Self::infinity(negative);
        }
        if self.is_zero() || other.is_special() {
            return Self::ZERO.with_sign(negative);
        }
        // Both start at their first bit, so the quotient has 64 bits or more.
        // The last of the two bits below it tells whether there is a rest.
        let (a, b) = (
            self.significand.leading_zeros(),
            other.significand.leading_zeros(),
        );
        let divisor = u128::from(other.significand << b);
        let dividend = u128::from(self.significand << a) << 64;
        let rest = (dividend % divisor) << 2;
        let more = u128::from(!rest.is_multiple_of(divisor));
        let quotient = ((dividend / divisor) << 2) | (rest / divisor) | more;
        let exponent = self.unit() - a as i32 - (other.unit() - b as i32) - 66;
        Self::round(negative, quotient, exponent)
    }
}

/// The formats of `f32` and `f64`.
struct Narrow {
    /// The bits after the first one of a significand.
    fraction: u32,
    bias: i32,
}

const SINGLE: Narrow = Narrow {
    fraction: 23,
    bias: 127,
};
const DOUBLE: Narrow = Narrow {
    fraction: 52,
    bias: 1023,
};

impl Narrow {
    /// The exponent field of infinities and NaNs.
    fn special(&self) -> u64 {
        self.bias as u64 * 2 + 1
    }

    /// The place of the sign.
    fn sign(&self) -> u32 {
        self.fraction + self.special().count_ones()
    }

    /// The exponent of the last bit of the smallest values.
    fn lowest(&self) -> i32 {
        1 - self.bias - self.fraction as i32
    }
}

pub use host_float::{
    ExtendedFormat, format_payload, scan_double_with_end as scan_double_value,
    scan_float_with_end as scan_float_value,
};

pub fn scan_float(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_float_value(text);
    (LongDouble::from_float(value), end)
}

pub fn scan_double(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_double_value(text);
    (LongDouble::from_double(value), end)
}

/// The number that `text` starts with, and its length. C reads a double with
/// the same grammar, so its function finds the end.
pub fn scan_long_double(text: &CStr) -> (LongDouble, usize) {
    let end = scan_double_value(text).1;
    let number = text.to_bytes()[..end].trim_ascii_start();
    let (negative, digits) = match number {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, number),
    };
    let value = match digits.first() {
        None => LongDouble::ZERO,
        Some(b'i' | b'I') => LongDouble::infinity(false),
        Some(b'n' | b'N') => LongDouble::from_words(INTEGER | QUIET, SPECIAL),
        _ => {
            let (mut low, mut high) = (0, 0);
            let length = digits.len() as u32;
            let fits = ScanInterchangeValue(digits, length, &kExtended80, &mut low, &mut high)
                .expect("memory for the digits of a number");
            if fits {
                LongDouble::from_raw_words(low, high)
            } else {
                LongDouble::infinity(false)
            }
        }
    };
    (value.with_sign(negative), end)
}

/// The decimal digits of `significand * 2^unit`, and the power of ten that the
/// last one stands for.
fn decimal(significand: u64, unit: i32) -> (Vec<u8>, i32) {
    const LIMB: u128 = 10u128.pow(18);
    let mut limbs = vec![
        u128::from(significand) % LIMB,
        u128::from(significand) / LIMB,
    ];
    // A half is five tenths. A limb times the greatest factor fits.
    let (factor, step) = if unit < 0 { (5u128, 24) } else { (2, 58) };
    let mut left = unit.unsigned_abs();
    while left != 0 {
        let count = left.min(step);
        left -= count;
        let factor = factor.pow(count);
        let mut carry = 0;
        for limb in &mut limbs {
            let product = *limb * factor + carry;
            *limb = product % LIMB;
            carry = product / LIMB;
        }
        if carry != 0 {
            limbs.push(carry);
        }
    }
    let mut digits = Vec::new();
    for limb in limbs.iter().rev() {
        write!(digits, "{limb:018}").unwrap();
    }
    let zeros = digits.iter().take_while(|&&digit| digit == b'0').count();
    digits.drain(..zeros);
    (digits, unit.min(0))
}

/// Keeps `count` digits of a number, rounded to the nearest with ties to the
/// even one. Returns the power of ten of the first.
fn keep(digits: &mut Vec<u8>, last: i32, count: usize) -> i32 {
    let first = last + digits.len() as i32 - 1;
    if digits.len() <= count {
        return first;
    }
    let rest = digits.split_off(count);
    let more = rest[1..].iter().any(|&digit| digit != b'0');
    let odd = digits[count - 1] & 1 != 0;
    if rest[0] < b'5' || (rest[0] == b'5' && !more && !odd) {
        return first;
    }
    for digit in digits.iter_mut().rev() {
        if *digit != b'9' {
            *digit += 1;
            return first;
        }
        *digit = b'0';
    }
    digits.insert(0, b'1');
    digits.pop();
    first + 1
}

/// What C writes for `%.*Lg`, a number with at most `count` digits.
fn general(value: LongDouble, count: usize) -> String {
    let sign = if value.is_sign_negative() { "-" } else { "" };
    if value.is_special() {
        let name = if value.is_nan() { "nan" } else { "inf" };
        return format!("{sign}{name}");
    }
    if value.is_zero() {
        return format!("{sign}0");
    }
    let (mut digits, last) = decimal(value.significand, value.unit());
    let first = keep(&mut digits, last, count);
    let end = digits.iter().rposition(|&digit| digit != b'0').unwrap_or(0) + 1;
    digits.truncate(end);
    let digits = String::from_utf8(digits).unwrap();
    let point = |at: usize| match digits.split_at(at) {
        (whole, "") => whole.to_owned(),
        (whole, fraction) => format!("{whole}.{fraction}"),
    };
    match first {
        ..-4 => format!("{sign}{}e-{:02}", point(1), -first),
        -4..0 => format!("{sign}0.{}{digits}", "0".repeat((-first - 1) as usize)),
        _ if first as usize >= count => format!("{sign}{}e+{first:02}", point(1)),
        _ if first as usize >= end => {
            format!("{sign}{digits}{}", "0".repeat(first as usize + 1 - end))
        }
        _ => format!("{sign}{}", point(first as usize + 1)),
    }
}

fn write_text(buffer: &mut [u8; 64], text: &str) -> usize {
    buffer[..text.len()].copy_from_slice(text.as_bytes());
    buffer[text.len()] = 0;
    text.len()
}

pub fn format_extended(buffer: &mut [u8; 64], value: LongDouble, format: ExtendedFormat) -> usize {
    let text = match format {
        ExtendedFormat::Decimal20 => general(value, 20),
        ExtendedFormat::Decimal21 => general(value, 21),
    };
    write_text(buffer, &text)
}

pub fn format_extended_precision(buffer: &mut [u8; 64], value: LongDouble, digits: c_int) -> usize {
    write_text(buffer, &general(value, digits.max(1) as usize))
}

#[cfg(all(test, target_arch = "x86_64"))]
#[path = "long_double_extended80/tests.rs"]
mod tests;
