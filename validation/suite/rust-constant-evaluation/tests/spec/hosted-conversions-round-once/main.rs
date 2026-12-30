//! A conversion that the compiler computes rounds once, as the processor does:
//! from all bits of the integer to the type asked for.
use std::hint::black_box;

macro_rules! conversions {
    ($($from:ty => $to:ty: $($value:expr),*;)*) => {
        $($({
            const VALUE: $from = $value;
            const CONSTANT: $to = VALUE as $to;
            let value = VALUE;
            let (known, computed) = (value as $to, black_box(value) as $to);
            assert_eq!(CONSTANT.to_bits(), computed.to_bits(), "a constant from {value}");
            assert_eq!(known.to_bits(), computed.to_bits(), "a known value from {value}");
            println!("{value} {computed:?}");
        })*)*
    };
}

fn main() {
    conversions! {
        u64 => f32: (1 << 63) + (1 << 39), (1 << 63) + (1 << 39) + 1, (1 << 63) + (3 << 39) - 1, u64::MAX;
        u64 => f64: (1 << 63) + (1 << 10), (1 << 63) + (1 << 10) + 1, (1 << 63) + (3 << 10) - 1, u64::MAX;
        i64 => f32: (1 << 62) + (1 << 38) + 1, -(1 << 62) - (1 << 38) - 1, i64::MIN, i64::MAX;
        i64 => f64: (1 << 62) + (1 << 9) + 1, -(1 << 62) - (1 << 9) - 1, i64::MIN, i64::MAX;
        u128 => f32: (1 << 100) + (1 << 76), (1 << 100) + (1 << 76) + 1, u128::MAX;
        u128 => f64: (1 << 100) + (1 << 47), (1 << 100) + (1 << 47) + 1, u128::MAX;
        i128 => f64: -(1 << 100) - (1 << 47) - 1, i128::MIN, i128::MAX;
    }
}
