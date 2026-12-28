//! Constants, statics and lengths that call `const` functions of another
//! crate. `rotate_left` is an intrinsic with a body in Rust 1.101: compiled
//! code never calls that body, and an evaluator must not need it either.

use std::hint::black_box;

const MIXED: u32 = bits::mix(3, 4);
static TABLE: [u32; 4] = bits::table(7);
static BACK: &[u64] = &[bits::back(1, 1), bits::back(1, 64), bits::back(6, 65)];
const WIDE: [u128; 2] = bits::wide(3);

fn joined() -> [u8; bits::joined(0, 0x90, 4) as usize] {
    [bits::joined(0xab, 0xcd, 4); _]
}

fn main() {
    println!("{MIXED:08x} {:08x}", bits::mix(black_box(3), black_box(4)));
    println!("{TABLE:08x?}");
    println!("{BACK:x?}");
    println!("{:x} {:x}", WIDE[0], WIDE[1]);
    println!("{:x?} {}", joined(), TABLE == bits::table(black_box(7)));
}
