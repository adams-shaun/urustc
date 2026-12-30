//! Exact IEEE 754 binary arithmetic on encoded bits, for the float
//! formats the host cannot compute: `f16` and `f128` constants
//! (`primitive-constants/float-wide-bounds`), whose LowIR values are
//! their bits ([`crate::lower`]'s constant evaluation).
//!
//! A finite operand is `mant * 2^exp`. Addition and subtraction align
//! both to the smaller exponent, multiplication multiplies the
//! significands, division keeps the ratio; each exact result is rounded
//! once to nearest with ties to even ([`super::float::round_ratio`]), as
//! is the sum of an exact product in [`fused`]. The remainder is the
//! dividend less a multiple of the divisor, which is always exact, and
//! [`round`] gives an integer. A NaN result is the format's positive quiet
//! NaN; infinities and signed zeros follow IEEE 754 (an exact zero sum is
//! `+0` unless both addends are `-0`).

use std::cmp::Ordering;

use super::FloatTy;
use super::float::{Big, F16, F32, F64, F128, Format, round_ratio};

/// A decoded operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Nan,
    /// An infinity, negative when `true`.
    Inf(bool),
    /// `(-1)^neg * mant * 2^exp`; a zero has `mant == 0`.
    Finite {
        neg: bool,
        exp: i64,
        mant: u128,
    },
}

/// A binary arithmetic operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    /// `x - y * trunc(x / y)`, with the sign of `x`.
    Rem,
}

/// Which integer a value is rounded to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    Down,
    Up,
    Zero,
    /// The nearest, or the one away from zero of two.
    Nearest,
    /// The nearest, or the even one of two.
    NearestEven,
}

fn format(ty: FloatTy) -> &'static Format {
    match ty {
        FloatTy::F16 => &F16,
        FloatTy::F32 => &F32,
        FloatTy::F64 => &F64,
        FloatTy::F128 => &F128,
    }
}

fn sign_bit(f: &Format) -> u128 {
    1 << (f.precision + f.exponent_bits - 1)
}

fn decode(bits: u128, f: &Format) -> Class {
    let fraction_bits = f.precision - 1;
    let neg = bits & sign_bit(f) != 0;
    let biased = (bits >> fraction_bits) & ((1 << f.exponent_bits) - 1);
    let fraction = bits & ((1 << fraction_bits) - 1);
    let all_ones = (1 << f.exponent_bits) - 1;
    let unit = f.emin() - (f.p() - 1);
    match (biased, fraction) {
        (b, 0) if b == all_ones => Class::Inf(neg),
        (b, _) if b == all_ones => Class::Nan,
        (0, _) => Class::Finite {
            neg,
            exp: unit,
            mant: fraction,
        },
        (b, _) => Class::Finite {
            neg,
            exp: b as i64 - f.emax() - (f.p() - 1),
            mant: fraction | 1 << fraction_bits,
        },
    }
}

fn nan(f: &Format) -> u128 {
    f.infinity() | 1 << (f.precision - 2)
}

fn signed(bits: u128, neg: bool, f: &Format) -> u128 {
    if neg { bits | sign_bit(f) } else { bits }
}

/// The bits of `(-1)^neg * num / den * 2^exp` in `f`.
fn rounded(neg: bool, (num, den): (Big, Big), exp: i64, f: &Format) -> u128 {
    if num.is_zero() {
        return signed(0, neg, f);
    }
    signed(round_ratio(num, den, exp, f), neg, f)
}

/// `x op y` over operands of type `ty`, as bits.
pub fn binary(op: Op, x: u128, y: u128, ty: FloatTy) -> u128 {
    let f = format(ty);
    let (a, b) = (decode(x, f), decode(y, f));
    let (a, b) = match (a, b) {
        (Class::Nan, _) | (_, Class::Nan) => return nan(f),
        pair => pair,
    };
    match op {
        Op::Add | Op::Sub => {
            let b = match (op, b) {
                (Op::Sub, Class::Inf(n)) => Class::Inf(!n),
                (Op::Sub, Class::Finite { neg, exp, mant }) => Class::Finite {
                    neg: !neg,
                    exp,
                    mant,
                },
                (_, b) => b,
            };
            add(a, b, f)
        }
        Op::Mul => match (a, b) {
            (Class::Inf(_), Class::Finite { mant: 0, .. })
            | (Class::Finite { mant: 0, .. }, Class::Inf(_)) => nan(f),
            (Class::Inf(p), Class::Inf(q))
            | (Class::Inf(p), Class::Finite { neg: q, .. })
            | (Class::Finite { neg: p, .. }, Class::Inf(q)) => signed(f.infinity(), p != q, f),
            (
                Class::Finite {
                    neg: p,
                    exp: e,
                    mant: m,
                },
                Class::Finite {
                    neg: q,
                    exp: g,
                    mant: n,
                },
            ) => rounded(p != q, (Big::product(m, n), Big::wide(1)), e + g, f),
            _ => nan(f),
        },
        Op::Div => match (a, b) {
            (Class::Inf(_), Class::Inf(_)) => nan(f),
            (Class::Finite { mant: 0, .. }, Class::Finite { mant: 0, .. }) => nan(f),
            (Class::Inf(p), Class::Finite { neg: q, .. }) => signed(f.infinity(), p != q, f),
            (Class::Finite { neg: p, .. }, Class::Inf(q)) => signed(0, p != q, f),
            (
                Class::Finite { neg: p, .. },
                Class::Finite {
                    neg: q, mant: 0, ..
                },
            ) => signed(f.infinity(), p != q, f),
            (
                Class::Finite {
                    neg: p,
                    exp: e,
                    mant: m,
                },
                Class::Finite {
                    neg: q,
                    exp: g,
                    mant: n,
                },
            ) => rounded(p != q, (Big::wide(m), Big::wide(n)), e - g, f),
            _ => nan(f),
        },
        Op::Rem => match (a, b) {
            (Class::Inf(_), _) | (_, Class::Finite { mant: 0, .. }) => nan(f),
            (
                Class::Finite { neg, exp, mant },
                Class::Finite {
                    exp: g, mant: n, ..
                },
            ) => {
                let (rest, exp) = remainder((mant, exp), (n, g));
                rounded(neg, (Big::wide(rest), Big::wide(1)), exp, f)
            }
            _ => x,
        },
    }
}

/// `m * 2^e` modulo `n * 2^g`, both of at most 113 bits, `n` not zero: the
/// rest's significand and exponent.
fn remainder((m, e): (u128, i64), (n, g): (u128, i64)) -> (u128, i64) {
    if e < g {
        // The divisor in units of the smaller exponent, if it is not
        // larger than any dividend.
        return match g - e < i64::from(n.leading_zeros()) {
            true => (m % (n << (g - e)), e),
            false => (m, e),
        };
    }
    let mut rest = m % n;
    for _ in g..e {
        if rest == 0 {
            break;
        }
        rest = (rest << 1) % n;
    }
    (rest, g)
}

/// `x * y + z` of type `ty`, rounded once.
pub fn fused(x: u128, y: u128, z: u128, ty: FloatTy) -> u128 {
    let f = format(ty);
    match (decode(x, f), decode(y, f), decode(z, f)) {
        (Class::Nan, _, _) | (_, Class::Nan, _) | (_, _, Class::Nan) => nan(f),
        (
            Class::Finite {
                neg: p,
                exp: e,
                mant: m,
            },
            Class::Finite {
                neg: q,
                exp: g,
                mant: n,
            },
            Class::Finite { neg, exp, mant },
        ) => add_finite(
            (p != q, Big::product(m, n), e + g),
            (neg, Big::wide(mant), exp),
            f,
        ),
        (Class::Finite { .. }, Class::Finite { .. }, Class::Inf(_)) => z,
        // The product is an infinity or a NaN.
        _ => binary(Op::Add, binary(Op::Mul, x, y, ty), z, ty),
    }
}

/// `x` of type `ty` rounded to an integer; a zero has the sign of `x`.
pub fn round(x: u128, ty: FloatTy, how: Round) -> u128 {
    let f = format(ty);
    let (neg, exp, mant) = match decode(x, f) {
        Class::Nan => return nan(f),
        Class::Finite { neg, exp, mant } if exp < 0 && mant != 0 => (neg, -exp, mant),
        _ => return x,
    };
    // The integral part, and how the rest compares with a half.
    let whole = mant.checked_shr(exp as u32).unwrap_or(0);
    let half = match exp <= 127 {
        true => (mant & ((1 << exp) - 1)).cmp(&(1 << (exp - 1))),
        false => Ordering::Less,
    };
    let exact = exp <= 127 && mant & ((1 << exp) - 1) == 0;
    let up = match how {
        Round::Down => neg,
        Round::Up => !neg,
        Round::Zero => false,
        Round::Nearest => half != Ordering::Less,
        Round::NearestEven => {
            half == Ordering::Greater || half == Ordering::Equal && whole & 1 == 1
        }
    };
    let whole = whole + u128::from(up && !exact);
    rounded(neg, (Big::wide(whole), Big::wide(1)), 0, f)
}

/// The rounded sum of `a` and `b` (neither a NaN).
fn add(a: Class, b: Class, f: &Format) -> u128 {
    match (a, b) {
        (Class::Inf(p), Class::Inf(q)) if p != q => nan(f),
        (Class::Inf(n), _) | (_, Class::Inf(n)) => signed(f.infinity(), n, f),
        (
            Class::Finite {
                neg: p,
                exp: e,
                mant: m,
            },
            Class::Finite {
                neg: q,
                exp: g,
                mant: n,
            },
        ) => add_finite((p, Big::wide(m), e), (q, Big::wide(n), g), f),
        _ => nan(f),
    }
}

/// The rounded sum of `(-1)^p * x * 2^e` and `(-1)^q * y * 2^g`.
fn add_finite(
    (p, mut x, e): (bool, Big, i64),
    (q, mut y, g): (bool, Big, i64),
    f: &Format,
) -> u128 {
    if x.is_zero() && y.is_zero() {
        return signed(0, p && q, f);
    }
    // Both scaled to the smaller exponent.
    let low = e.min(g);
    x.shl((e - low) as u64);
    y.shl((g - low) as u64);
    if p == q {
        x.add_assign(&y);
        return rounded(p, (x, Big::wide(1)), low, f);
    }
    match x.cmp(&y) {
        Ordering::Equal => 0,
        Ordering::Greater => {
            x.sub_assign(&y);
            rounded(p, (x, Big::wide(1)), low, f)
        }
        Ordering::Less => {
            y.sub_assign(&x);
            rounded(q, (y, Big::wide(1)), low, f)
        }
    }
}

/// How `x` compares with `y` (both of type `ty`); `None` when either is a
/// NaN.
pub fn compare(x: u128, y: u128, ty: FloatTy) -> Option<Ordering> {
    let f = format(ty);
    let key = |c: Class| -> Option<(i8, i64, u128)> {
        Some(match c {
            Class::Nan => return None,
            Class::Inf(neg) => (if neg { -2 } else { 2 }, 0, 0),
            Class::Finite { mant: 0, .. } => (0, 0, 0),
            Class::Finite { neg, exp, mant } => {
                // A normalized magnitude: its top bit's exponent first.
                let top = exp + 127 - i64::from(mant.leading_zeros());
                (if neg { -1 } else { 1 }, top, mant << mant.leading_zeros())
            }
        })
    };
    let (a, b) = (key(decode(x, f))?, key(decode(y, f))?);
    let magnitude = (a.1, a.2).cmp(&(b.1, b.2));
    Some(match a.0.cmp(&b.0) {
        Ordering::Equal if a.0 < 0 => magnitude.reverse(),
        Ordering::Equal if a.0 == 1 => magnitude,
        other => other,
    })
}

/// Float bits `x` of type `from` as type `to`, rounded.
pub fn convert(x: u128, from: FloatTy, to: FloatTy) -> u128 {
    let (f, t) = (format(from), format(to));
    match decode(x, f) {
        Class::Nan => nan(t),
        Class::Inf(neg) => signed(t.infinity(), neg, t),
        Class::Finite { neg, exp, mant } => rounded(neg, (Big::wide(mant), Big::wide(1)), exp, t),
    }
}

/// Integer `magnitude` (negated when `neg`) as float type `to`, rounded.
pub fn from_int(magnitude: u128, neg: bool, to: FloatTy) -> u128 {
    let t = format(to);
    rounded(neg, (Big::wide(magnitude), Big::wide(1)), 0, t)
}

/// Float bits `x` of type `from` truncated toward zero: its magnitude
/// (saturated at `u128::MAX`) and sign; `None` for a NaN.
pub fn to_int(x: u128, from: FloatTy) -> Option<(u128, bool)> {
    match decode(x, format(from)) {
        Class::Nan => None,
        Class::Inf(neg) => Some((u128::MAX, neg)),
        Class::Finite { neg, exp, mant } => {
            let magnitude = match exp {
                e if e >= 0 && mant != 0 && e >= i64::from(mant.leading_zeros()) => u128::MAX,
                e if e >= 0 => mant << e,
                e if e <= -128 => 0,
                e => mant >> -e,
            };
            Some((magnitude, neg))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FloatTy, Op, Round, binary, compare, convert, from_int, fused, round, to_int};
    use std::cmp::Ordering;

    const H_MAX: u128 = 0x7bff;
    const Q_MAX: u128 = (0x7ffe_u128 << 112) | ((1 << 112) - 1);
    const Q_ONE: u128 = 0x3fff_u128 << 112;

    #[test]
    fn matches_the_host_formats() {
        for (a, b) in [
            (1.5f64, 2.25f64),
            (0.1, 0.2),
            (1e300, 1e300),
            (3.0, -7.0),
            (1e-310, 3e-310),
            (-1e300, 7e-310),
            (7.5, -2.5),
            (-0.0, 3.0),
            (f64::INFINITY, 1.0),
            (4.0, f64::NEG_INFINITY),
        ] {
            let (x, y) = (u128::from(a.to_bits()), u128::from(b.to_bits()));
            for (op, want) in [
                (Op::Add, a + b),
                (Op::Sub, a - b),
                (Op::Mul, a * b),
                (Op::Div, a / b),
                (Op::Rem, a % b),
            ] {
                let want = if want.is_nan() { f64::NAN } else { want };
                assert_eq!(
                    binary(op, x, y, FloatTy::F64),
                    u128::from(want.to_bits()),
                    "{a} {op:?} {b}"
                );
            }
            assert_eq!(compare(x, y, FloatTy::F64), a.partial_cmp(&b));
            let single = convert(x, FloatTy::F64, FloatTy::F32);
            assert_eq!(single, u128::from((a as f32).to_bits()));
        }
    }

    #[test]
    fn wide_extremes() {
        // MAX * 1.0, MIN * 1.0, MAX / 3.0 (the reference's value).
        assert_eq!(binary(Op::Mul, H_MAX, 0x3c00, FloatTy::F16), H_MAX);
        let q_min = Q_MAX | 1 << 127;
        assert_eq!(binary(Op::Mul, q_min, Q_ONE, FloatTy::F128), q_min);
        let three = from_int(3, false, FloatTy::F128);
        assert_eq!(
            binary(Op::Div, Q_MAX, three, FloatTy::F128),
            170127337335513138858011222392339518805
        );
        // Overflow, NaN, the half's rounding.
        assert_eq!(binary(Op::Add, H_MAX, H_MAX, FloatTy::F16), 0x7c00);
        assert_eq!(binary(Op::Sub, 0x7c00, 0x7c00, FloatTy::F16), 0x7e00);
        assert_eq!(
            compare(Q_MAX, q_min, FloatTy::F128),
            Some(Ordering::Greater)
        );
        assert_eq!(to_int(H_MAX, FloatTy::F16), Some((65504, false)));
        assert_eq!(
            convert(H_MAX, FloatTy::F16, FloatTy::F64),
            u128::from(65504f64.to_bits())
        );
    }

    #[test]
    fn rounds_and_fuses_as_the_host() {
        let bits = |x: f64| match x.is_nan() {
            true => u128::from(f64::NAN.to_bits()),
            false => u128::from(x.to_bits()),
        };
        let values = [
            0.0,
            -0.0,
            0.4,
            0.5,
            -0.5,
            1.5,
            -2.5,
            2.7,
            1e-310,
            -7e-5,
            1e15 + 0.5,
            4503599627370497.5,
            -1e300,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        for x in values {
            for (how, want) in [
                (Round::Down, x.floor()),
                (Round::Up, x.ceil()),
                (Round::Zero, x.trunc()),
                (Round::Nearest, x.round()),
                (Round::NearestEven, x.round_ties_even()),
            ] {
                assert_eq!(round(bits(x), FloatTy::F64, how), bits(want), "{x} {how:?}");
            }
            // MinGW's `fma` rounds twice.
            let factors = values.into_iter().filter(|_| cfg!(not(windows)));
            for (y, z) in factors.flat_map(|y| values.map(|z| (y, z))) {
                let sum = fused(bits(x), bits(y), bits(z), FloatTy::F64);
                assert_eq!(sum, bits(x.mul_add(y, z)), "{x} * {y} + {z}");
            }
        }
    }
}
