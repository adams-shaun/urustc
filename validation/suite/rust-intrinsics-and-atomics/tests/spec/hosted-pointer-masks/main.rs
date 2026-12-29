//! `mask` clears bits of an address. The pointer keeps what it may reach, and its length.
#![feature(ptr_mask)]

#[repr(align(64))]
struct Block([u8; 64]);

/// A tag in the low bits, which an aligned address leaves free.
fn untagged(tagged: *const u32) -> (*const u32, usize) {
    (tagged.mask(!3), tagged.addr() & 3)
}

fn main() {
    let mut block = Block(std::array::from_fn(|at| at as u8));
    let inside = block.0.as_mut_ptr().wrapping_add(39);
    unsafe {
        println!("{} {}", *inside.mask(!7), *inside.mask(!63).add(3));
        *inside.mask(usize::MAX << 4) = 99;
        println!("{} {}", block.0[32], inside.mask(0).is_null());
    }
    let slice: *const [u8] = &block.0[33..44];
    let start = slice.mask(!31);
    println!("{} {}", start.len(), unsafe { (&*start)[1] });
    let number = 7u32;
    let (address, tag) = untagged((&raw const number).map_addr(|address| address | 2));
    println!("{} {tag}", unsafe { *address });
}
