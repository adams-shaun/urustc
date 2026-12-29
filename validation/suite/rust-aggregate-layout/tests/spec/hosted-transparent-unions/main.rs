//! With `transparent_unions` a union of one field with a size has that
//! field's layout and calling convention.

#![cfg_attr(not(ungated), feature(transparent_unions))]

use std::mem::ManuallyDrop;

#[repr(transparent)]
union Slot<T> {
    value: ManuallyDrop<T>,
    empty: (),
}

#[cfg(nontrivial)]
#[repr(transparent)]
union Refused {
    value: u32,
    half: u16,
}

extern "C" fn half(slot: Slot<f64>) -> Slot<f64> {
    let value = unsafe { ManuallyDrop::into_inner(slot.value) };
    Slot {
        value: ManuallyDrop::new(value / 2.0),
    }
}

fn main() {
    let half: extern "C" fn(Slot<f64>) -> Slot<f64> = half;
    let half: extern "C" fn(f64) -> f64 = unsafe { std::mem::transmute(half) };
    println!("{}", half(3.0));
    println!("{} {}", size_of::<Slot<u16>>(), align_of::<Slot<u16>>());
    let empty = Slot::<String> { empty: () };
    println!("{:?}", unsafe { empty.empty });
}
