// The hints of all `repr` attributes of a type make one list. The same hint
// twice in it says nothing new.
#![deny(repeated_reprs, unfulfilled_lint_expectations)]

use std::mem::{align_of, size_of};

#[repr(C)]
#[repr(align(8))]
struct Apart(u8);

// Not the same hint: the larger alignment holds.
#[repr(align(16), align(4))]
struct Larger(u8);

#[expect(repeated_reprs)]
#[repr(C, align(8), C)]
struct Expected(u8, u32);

#[cfg(one_attribute)]
#[repr(C, C)]
struct Twice(u8);

#[cfg(two_attributes)]
#[repr(align(4))]
#[derive(Clone)]
#[repr(C, align(4))]
struct Twice(u8);

#[cfg(a_union)]
#[repr(packed, packed(1))]
union Twice {
    byte: u8,
}

#[cfg(an_enum)]
#[repr(u8)]
#[repr(u8)]
enum Twice {
    One,
}

fn main() {
    println!("{} {}", size_of::<Apart>(), align_of::<Apart>());
    println!("{} {}", size_of::<Larger>(), align_of::<Larger>());
    println!("{} {}", size_of::<Expected>(), align_of::<Expected>());
    println!("{}", Apart(1).0 + Larger(2).0 + Expected(3, 4).0);
}
