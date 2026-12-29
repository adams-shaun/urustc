//! A constant without bytes needs no storage. A reference to one is its
//! alignment as an address, in functions and in constants alike, so the
//! empty slice of a constant and an empty vector begin at the same address.
//! A static has a place of its own whatever its size.

use std::fmt::Debug;

#[derive(Debug)]
#[repr(align(64))]
struct Aligned;

const UNIT: &() = &();
const EMPTY: &[u32] = &[];
static NOTHING: [u64; 0] = [];

const fn empty() -> &'static [u64] {
    &[]
}

fn address<T: ?Sized>(of: &'static T) -> usize {
    (&raw const *of).cast::<u8>().addr()
}

fn main() {
    println!("{} {}", address(&()), address(UNIT));
    println!("{} {}", address(&Aligned), address(&[Aligned; 0]));
    println!("{} {}", address(empty()), address(EMPTY));
    println!("{} {}", address(""), address(b""));
    let object: &'static dyn Debug = &Aligned;
    println!("{} {object:?}", address(object));
    let numbers: &'static mut [u16] = &mut [];
    println!("{} {}", numbers.as_ptr().addr(), numbers.len());

    let none = Vec::<i32>::new();
    assert_eq!(none.as_ptr(), <&[i32]>::default().as_ptr());
    assert!(address(&NOTHING) > 8);
}
