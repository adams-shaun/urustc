//! A C function passes a vector as one value of the instance, which only a
//! module with `simd128` has: its definition and its calls need the feature.

use std::arch::wasm32::*;

#[target_feature(enable = "simd128")]
extern "C" fn refill(shelf: v128, by: i32) -> v128 {
    i32x4_add(shelf, i32x4_splat(by))
}

#[target_feature(enable = "simd128")]
fn day() {
    let shelf = refill(i32x4(1, 2, 3, 4), 10);
    println!("{}", i32x4_extract_lane::<3>(shelf));
}

fn main() {
    day();

    #[cfg(definition)]
    {
        extern "C" fn plain(_: v128) {}
        println!("{}", plain as *const () as usize);
    }

    #[cfg(call)]
    println!("{}", i32x4_extract_lane::<3>(refill(i32x4_splat(1), 2)));
}
