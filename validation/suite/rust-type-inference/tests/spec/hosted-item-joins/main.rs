//! Two function items are one type only if their arguments are. `Outer` and
//! `Inner` unify up to their lifetimes, but each binds another one: the
//! items meet at the pointer `fn() -> usize`, as items of two functions do.
//! An intrinsic is called, and never becomes a pointer.

use std::mem::{size_of_val, transmute};

const POINTER: usize = size_of::<usize>();

type Outer = for<'a> fn(&'static (), &'a ());
type Inner = for<'a> fn(&'a (), &'static ());

fn size<T>() -> usize {
    size_of::<T>()
}

fn choose(first: bool) -> usize {
    let (outer, inner) = (size::<Outer>, size::<Inner>);
    let chosen = if first { outer } else { inner };
    // A pointer, which takes any function of its signature.
    let mut other = chosen;
    if !first {
        other = size::<u8>;
    }
    (size_of_val(&chosen) + other()) / POINTER
}

fn main() {
    println!("{} {}", choose(true), choose(false));
    let list = [size::<Outer>, size::<Inner>];
    println!("{} {}", size_of_val(&list) / POINTER, list[1]() / POINTER);

    // One type: its values have no size.
    let same = match list.len() {
        2 => size::<fn(&u8)>,
        _ => size::<for<'b> fn(&'b u8)>,
    };
    println!("{} {}", size_of_val(&same), same() / POINTER);

    let bits = transmute::<f32, u32>;
    // SAFETY: an f32 has as many bits, and all make a u32.
    println!("{:#x} {}", unsafe { bits(1.0) }, size_of_val(&[bits, bits]));

    #[cfg(coerced)]
    let _pointer: unsafe fn(f32) -> u32 = transmute;
    #[cfg(cast)]
    let _pointer = transmute::<f32, u32> as *const ();
    #[cfg(joined)]
    let _pointers = [transmute::<f32, u32>, transmute::<f32, i32> as _];
    #[cfg(one)]
    {
        let mut same = size::<fn(&u8)>;
        same = size::<u8>;
    }
}
