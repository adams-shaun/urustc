//! The sine, computed with so many bits that rounding to 64 gives the nearest
//! value. A number is its limbs of 32 bits: the integer, then the fraction.
use super::LongDouble;

/// The limbs that a fraction has to spare after the reduction. A value of 64
/// bits is never so close to a multiple of pi that half of them would not do.
const SPARE: usize = 8;

fn divide(number: &mut [u32], divisor: u32) {
    let mut rest = 0;
    for limb in number {
        let part = rest << 32 | u64::from(*limb);
        *limb = (part / u64::from(divisor)) as u32;
        rest = part % u64::from(divisor);
    }
}

fn add(number: &mut [u32], other: &[u32]) {
    let mut carry = 0;
    for (limb, &other) in number.iter_mut().zip(other).rev() {
        let sum = u64::from(*limb) + u64::from(other) + carry;
        *limb = sum as u32;
        carry = sum >> 32;
    }
}

/// The other number must not be greater.
fn subtract(number: &mut [u32], other: &[u32]) {
    let mut borrow = false;
    for (limb, &other) in number.iter_mut().zip(other).rev() {
        let (part, first) = limb.overflowing_sub(other);
        let (rest, second) = part.overflowing_sub(u32::from(borrow));
        *limb = rest;
        borrow = first || second;
    }
}

fn double(number: &mut [u32]) {
    let mut carry = 0;
    for limb in number.iter_mut().rev() {
        (*limb, carry) = (*limb << 1 | carry, *limb >> 31);
    }
}

/// The product, cut off after as many limbs as the factors have.
fn product(left: &[u32], right: &[u32]) -> Vec<u32> {
    let mut all = vec![0u32; left.len() + right.len()];
    for (i, &a) in left.iter().enumerate().rev() {
        let mut carry = 0;
        for (j, &b) in right.iter().enumerate().rev() {
            let sum = u64::from(a) * u64::from(b) + u64::from(all[i + j + 1]) + carry;
            all[i + j + 1] = sum as u32;
            carry = sum >> 32;
        }
        all[i] = carry as u32;
    }
    // Two integers of one limb have a product of two.
    all[1..=left.len()].to_vec()
}

fn is_zero(number: &[u32]) -> bool {
    number.iter().all(|&limb| limb == 0)
}

/// `first`, less the second term, plus the third, and so on until a term is
/// zero. `next` makes a term from the one before and its number.
fn alternating(first: Vec<u32>, mut next: impl FnMut(&mut Vec<u32>, u32) -> Vec<u32>) -> Vec<u32> {
    let mut sum = first.clone();
    let mut state = first;
    for number in 1.. {
        let term = next(&mut state, number);
        if is_zero(&term) {
            break;
        }
        if number % 2 == 1 {
            subtract(&mut sum, &term);
        } else {
            add(&mut sum, &term);
        }
    }
    sum
}

/// The angle whose tangent is one part in `whole`.
fn arc_tangent(whole: u32, limbs: usize) -> Vec<u32> {
    let mut first = vec![0; limbs];
    first[0] = 1;
    divide(&mut first, whole);
    alternating(first, |power, number| {
        divide(power, whole * whole);
        let mut term = power.clone();
        divide(&mut term, 2 * number + 1);
        term
    })
}

/// Half of pi by Machin's formula: 8 atan(1/5) - 2 atan(1/239).
fn quarter_turn(limbs: usize) -> Vec<u32> {
    let mut angle = arc_tangent(5, limbs);
    double(&mut angle);
    double(&mut angle);
    subtract(&mut angle, &arc_tangent(239, limbs));
    double(&mut angle);
    angle
}

pub(super) fn sine(value: LongDouble) -> LongDouble {
    if value.is_special() {
        return if value.is_nan() {
            value.quiet()
        } else {
            LongDouble::INDEFINITE
        };
    }
    // Below 2^-34 the next term, a sixth of the cube, is less than a quarter of
    // the last bit. This is also the way of a zero.
    let unit = value.unit();
    if unit < -97 {
        return value;
    }
    // The rest after division by a quarter turn, one bit of the quotient after
    // the other. Each doubles the error of the quarter turn.
    let limbs = 4 + SPARE + unit.max(0) as usize / 32;
    let quarter = quarter_turn(limbs);
    let mut rest = vec![0; limbs];
    rest[1] = (value.significand >> 32) as u32;
    rest[2] = value.significand as u32;
    let mut quadrant = 0;
    for _ in -64..unit {
        double(&mut rest);
        quadrant *= 2;
        if rest >= quarter {
            subtract(&mut rest, &quarter);
            quadrant += 1;
        }
        quadrant %= 4;
    }
    for _ in unit..-64 {
        divide(&mut rest, 2);
    }
    rest.truncate(4 + SPARE);

    // The sine starts with the angle, and the cosine with one.
    let odd = quadrant % 2;
    let square = product(&rest, &rest);
    if odd != 0 {
        rest.fill(0);
        rest[0] = 1;
    }
    let sum = alternating(rest, |term, number| {
        *term = product(term, &square);
        let factor = 2 * number - odd;
        divide(term, factor * (factor + 1));
        term.clone()
    });

    let first = sum.iter().position(|&limb| limb != 0).unwrap_or(0);
    let magnitude = (first..first + 4).fold(0, |magnitude, at| {
        magnitude << 32 | u128::from(sum.get(at).copied().unwrap_or(0))
    });
    let more = sum.get(first + 4..).is_some_and(|limbs| !is_zero(limbs));
    LongDouble::round(
        value.is_sign_negative() != (quadrant >= 2),
        magnitude | u128::from(more),
        -32 * (first as i32 + 3),
    )
}

#[cfg(test)]
#[path = "sine/tests.rs"]
mod tests;
