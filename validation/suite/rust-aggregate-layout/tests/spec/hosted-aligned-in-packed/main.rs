//! A packed type may hold one with `align(N)`: the packing bounds the
//! alignment of the field, however deep inside it stands.

#![allow(dead_code)]

use std::mem::offset_of;
use std::ptr::{addr_of, addr_of_mut};

#[repr(align(16))]
#[derive(Clone, Copy, PartialEq, Debug)]
struct Block([u8; 4]);

/// Has the alignment of `Block` without naming one.
#[derive(Clone, Copy)]
struct Around(u8, Block);

#[repr(packed)]
struct Tight {
    tag: u8,
    block: Block,
    last: u16,
}

#[repr(C, packed(4))]
struct Loose {
    tag: u8,
    block: Block,
    last: u16,
}

#[repr(packed(2))]
struct Deep {
    tag: u8,
    around: Around,
}

#[repr(packed)]
struct Generic<T>(u8, T);

#[repr(packed)]
union Either {
    byte: u8,
    block: Block,
}

/// C compilers disagree on this one, and the lint says so.
#[cfg_attr(not(reported), allow(aligned_fields_in_packed))]
mod shared {
    #[repr(C, align(8))]
    pub struct Aligned(pub u8);
    #[repr(C, packed)]
    pub struct Packed(pub u8, pub Aligned);
}

#[cfg(borrowed)]
fn borrow(tight: &Tight) -> &Block {
    &tight.block
}

fn main() {
    println!("{} {}", size_of::<Block>(), align_of::<Block>());
    println!("{} {}", size_of::<Tight>(), align_of::<Tight>());
    println!("{} {}", size_of::<Loose>(), align_of::<Loose>());
    println!("{} {}", offset_of!(Loose, block), offset_of!(Loose, last));
    println!("{} {}", size_of::<Deep>() % 2, align_of::<Deep>());
    println!(
        "{} {}",
        size_of::<Generic<Block>>(),
        size_of::<Generic<u8>>()
    );
    println!("{} {}", size_of::<Either>(), align_of::<Either>());
    println!(
        "{} {}",
        size_of::<shared::Packed>(),
        align_of::<shared::Packed>()
    );

    // Three neighbours: at least two of the blocks are not at 16 bytes.
    let mut rows = [0, 1, 2].map(|tag| Tight {
        tag,
        block: Block([tag; 4]),
        last: 9,
    });
    for row in &mut rows {
        let place = addr_of_mut!(row.block);
        let block = unsafe { place.read_unaligned() };
        unsafe { place.write_unaligned(Block(block.0.map(|byte| byte * 3 + 1))) };
    }
    for row in &rows {
        // A copy of the field, and a read through its address.
        let block = row.block;
        assert_eq!(block, unsafe { addr_of!(row.block).read_unaligned() });
        println!("{} {:?} {}", row.tag, block.0, { row.last });
    }
}
