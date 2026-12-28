//! `core` reads and writes an `f16` in decimal only where the target's
//! configuration says that its operations work.
#![allow(internal_features)]
#![feature(cfg_target_has_reliable_f16_f128, f16, f128)]

use std::hint::black_box;

fn main() {
    println!("{}", cfg!(target_has_reliable_f16));
    println!("{}", cfg!(target_has_reliable_f128));
    for text in [
        "1.0",
        "0.1",
        "65504",
        "65520",
        "6e-8",
        "2.9e-8",
        "nan",
        "-inf",
        "0.333251953125",
    ] {
        let value: f16 = text.parse().unwrap();
        println!(
            "{text}: {value:?} {value} {value:e} {value:.3} {:#06x}",
            value.to_bits()
        );
    }
    println!("{:?} {:?}", black_box(1.5f16) * black_box(2.25), f16::MAX);
    println!(
        "{:?} {:?}",
        black_box(2f16).sqrt(),
        black_box(3.5f16).round_ties_even()
    );
    println!("{:?}", black_box(f16::MAX) + black_box(f16::MAX));
    println!(
        "{:?} {:?}",
        black_box(0.1f64) as f16,
        black_box(0.1f16) as f64
    );
    println!("{:#x}", (black_box(1f128) / black_box(3f128)).to_bits());
}
