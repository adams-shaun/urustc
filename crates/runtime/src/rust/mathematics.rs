//! The mathematical functions of `f128` for macOS and for Windows, whose C
//! libraries have none.
//! std leaves their precision open. They have that of `f64`, and its range.
//!
//! rustc's std names them only in a program that uses one. Ours has the code
//! of its small functions too, and a C program that takes in the library
//! would not link without them. A program may have better ones, so these are
//! weak. (The GNU linker finds no weak definition in a library for Windows.)
#![feature(f128, float_erf, float_gamma, linkage)]
#![allow(internal_features)]

macro_rules! narrowed {
    ($($name:ident($($x:ident),+) = $narrow:expr;)+) => {$(
        #[cfg_attr(not(windows), linkage = "weak")]
        #[unsafe(no_mangle)]
        extern "C" fn $name($($x: f128),+) -> f128 {
            $(let $x = $x as f64;)+
            $narrow as f128
        }
    )+};
}

narrowed! {
    acosf128(x) = x.acos();
    acoshf128(x) = x.acosh();
    asinf128(x) = x.asin();
    asinhf128(x) = x.asinh();
    atan2f128(y, x) = y.atan2(x);
    atanf128(x) = x.atan();
    cbrtf128(x) = x.cbrt();
    cosf128(x) = x.cos();
    coshf128(x) = x.cosh();
    erfcf128(x) = x.erfc();
    erff128(x) = x.erf();
    exp2f128(x) = x.exp2();
    expf128(x) = x.exp();
    expm1f128(x) = x.exp_m1();
    hypotf128(x, y) = x.hypot(y);
    log10f128(x) = x.log10();
    log1pf128(x) = x.ln_1p();
    log2f128(x) = x.log2();
    logf128(x) = x.ln();
    powf128(x, y) = x.powf(y);
    sinf128(x) = x.sin();
    sinhf128(x) = x.sinh();
    tanf128(x) = x.tan();
    tanhf128(x) = x.tanh();
    tgammaf128(x) = x.gamma();
}

#[cfg_attr(not(windows), linkage = "weak")]
#[unsafe(no_mangle)]
extern "C" fn lgammaf128_r(x: f128, sign: &mut i32) -> f128 {
    let (logarithm, of_sign) = (x as f64).ln_gamma();
    *sign = of_sign;
    logarithm as f128
}
