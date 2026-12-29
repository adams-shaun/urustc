use super::*;

// The sine and the cosine of a constant f32. They are computed in f64 with
// operations that every machine rounds alike, so the output does not depend on
// the library of the machine that compiles.

/// Up to here the nearest multiple of pi/2 is subtracted without an error that
/// matters.
const kLargestAngle: f64 = 1024.0;
/// The first 33 bits of pi/2, so that a small multiple of it is exact, and the
/// rest.
const kQuarterHigh: f64 = f64::from_bits(0x3FF921FB54400000);
const kQuarterLow: f64 = f64::from_bits(0x3DD0B4611A626331);
/// More than all errors of the computation, relative to the result.
const kUncertain: f64 = 1.0 / (1u64 << 46) as f64;
const kTerms: u32 = 9;

/// The alternating series whose first term is `first`, where each term follows
/// from the previous one by x² / ((n + 1) (n + 2)).
fn series(first: f64, square: f64, mut n: f64) -> f64 {
    let (mut term, mut terms) = (first, [0.0; kTerms as usize]);
    for t in &mut terms {
        *t = term;
        term = -term * square / ((n + 1.0) * (n + 2.0));
        n += 2.0;
    }
    // The smallest ones first.
    terms.iter().rev().sum()
}

/// The f32 next to the sine or the cosine of `x`. `None` if `x` is too large, or
/// the result too close to the middle between two numbers.
pub(super) fn sine_of_constant(function: MathFunction, x: f32) -> Option<f32> {
    if x == 0.0 && function == MathFunction::Sin {
        // Its sign stays.
        return Some(x);
    }
    let x = f64::from(x);
    if x.is_nan() || x.abs() > kLargestAngle {
        return None;
    }
    let turns = (x / (kQuarterHigh + kQuarterLow) + 0.5).floor();
    let rest = x - turns * kQuarterHigh - turns * kQuarterLow;
    let quarter = turns as i64 + i64::from(function == MathFunction::Cos);
    let square = rest * rest;
    // The sine of a quarter turn more is the cosine.
    let size = match quarter & 1 {
        0 if turns == 0.0 => series(x, square, 1.0),
        0 => series(rest, square, 1.0),
        _ => series(1.0, square, 0.0),
    };
    let result = if quarter & 2 != 0 { -size } else { size };
    let (low, high) = (result - result * kUncertain, result + result * kUncertain);
    (low as f32 == high as f32).then_some(result as f32)
}
