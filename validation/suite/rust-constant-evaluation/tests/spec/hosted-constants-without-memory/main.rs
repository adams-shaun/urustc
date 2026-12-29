//! An object of less than 2^61 bytes has a layout. A constant that needs the
//! storage of one still fails when no compiler has that much memory.
use std::mem::size_of;

const LEN: usize = (1 << 47) - 1;

/// Its size is known without its storage.
const SIZE: usize = size_of::<[u8; LEN]>();

/// An array without bytes needs none, whatever its length.
const EMPTY: usize = {
    let units = [(); LEN];
    units.len()
};

#[cfg(LOCAL)]
#[allow(dead_code)]
const WRONG: () = {
    let _bytes = [0u8; LEN];
};

#[cfg(LENGTH)]
#[allow(dead_code)]
struct Wrong(
    [(); {
        let _bytes = [0u8; LEN];
        1
    }],
);

fn main() {
    println!("{} {}", SIZE == LEN, EMPTY == LEN);
}
