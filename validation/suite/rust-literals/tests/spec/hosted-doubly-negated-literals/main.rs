//! `-128i8` is a literal with a sign. A second negation is an operation on
//! that value, and overflows. Since Rust 1.99 the lint for operations reports
//! it, no longer the one for literals.

#![allow(double_negations)]

const LEAST: i8 = -128;
const SAME: i8 = -(-(-127));
#[cfg(constant)]
const PAST: i8 = -(-128);

fn main() {
    println!("{LEAST} {SAME} {} {}", --127i8, -(-0.0f64));
    println!("{}", -(-(i64::from(i32::MIN))));
    #[cfg(operation)]
    println!("{}", -(-128i8));
    #[cfg(borrowed)]
    println!("{}", &(--128i8));
    #[cfg(out_of_range)]
    println!("{}", 128i8);
}
