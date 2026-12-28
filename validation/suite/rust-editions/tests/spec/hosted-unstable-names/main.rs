//! Names that a stable program may not use, or may use only by another
//! path.

// `core::intrinsics` is unstable, though four of its functions were once
// reachable through it.
#[expect(unstable_imports)]
use std::intrinsics::copy as moved;
use std::ptr::copy;

mod intrinsics {
    pub use std::mem::transmute;
}

fn main() {
    let from = [1u8, 2, 3];
    let mut to = [0u8; 3];
    unsafe {
        moved(from.as_ptr(), to.as_mut_ptr(), 2);
        copy(&from[2], &mut to[2], 1);
        println!("{to:?} {:?}", intrinsics::transmute::<[u8; 3], [i8; 3]>(to));
    }
    #[expect(unstable_imports)]
    let bits: u32 = unsafe { std::intrinsics::transmute(['a']) };
    println!("{bits}");

    // Only an option's name is gated. Whether it is set does not matter.
    println!("{}", cfg!(any(debug_assertions, not(debug_assertions))));
}

#[cfg(import)]
use core::intrinsics::write_bytes as fill;

// What an unstable module of the library holds is as unstable as it is, and a
// glob names the module.
#[cfg(intrinsic)]
const LIKELY: fn(bool) -> bool = std::intrinsics::likely;

#[cfg(glob)]
use std::intrinsics::*;

#[cfg(imported_macro)]
use std::io::const_error;

#[cfg(called_macro)]
const NOTE: std::fmt::Arguments<'static> = std::format_args_nl!("note");

#[cfg(option)]
#[cfg(overflow_checks)]
fn checked() {}

#[cfg(option_value)]
const POSITION: bool = cfg!(relocation_model = "pic");

#[cfg(symbol)]
unsafe extern "C" {
    #[link_name = "llvm.sqrt.f32"]
    fn root(value: f32) -> f32;
}
