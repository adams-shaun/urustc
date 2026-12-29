//! The mathematical functions of `f128`. A C library has them, or the compiler brings its own,
//! and the last digits may differ.
#![feature(f128)]
use std::f128::consts::{E, LN_2, PI};
use std::hint::black_box;

fn near(name: &str, got: f128, expected: f128) {
    let far = (got - expected).abs() > 1e-13;
    println!("{name} {}", if far { "far" } else { "near" });
}

fn main() {
    let one = black_box(1.0f128);
    let half = one / 2.0;
    near("exp", one.exp(), E);
    near("exp2", (one * 3.0).exp2(), 8.0);
    near("exp_m1", LN_2.exp_m1(), one);
    near("ln", (one * 2.0).ln(), LN_2);
    near("ln_1p", one.ln_1p(), LN_2);
    near("log2", (one * 32.0).log2(), 5.0);
    near("log10", (one * 1000.0).log10(), 3.0);
    near("powf", (one * 2.0).powf(10.0), 1024.0);
    near("sin", (PI / 6.0).sin(), half);
    near("cos", (PI / 3.0).cos(), half);
    near("tan", (PI / 4.0).tan(), one);
    near("asin", half.asin(), PI / 6.0);
    near("acos", half.acos(), PI / 3.0);
    near("atan", one.atan(), PI / 4.0);
    near("atan2", one.atan2(-one), PI * 3.0 / 4.0);
    near("sinh", LN_2.sinh(), one * 3.0 / 4.0);
    near("cosh", LN_2.cosh(), one * 5.0 / 4.0);
    near("tanh", LN_2.tanh(), one * 3.0 / 5.0);
    near("asinh", (one * 3.0 / 4.0).asinh(), LN_2);
    near("acosh", (one * 5.0 / 4.0).acosh(), LN_2);
    near("cbrt", (one * 27.0).cbrt(), 3.0);
    near("hypot", (one * 3.0).hypot(4.0), 5.0);
    println!(
        "{} {}",
        (-one).ln().is_nan(),
        (-half).powf(3.0).is_sign_negative()
    );
}
