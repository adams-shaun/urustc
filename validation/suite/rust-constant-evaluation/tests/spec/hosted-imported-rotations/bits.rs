//! `const` functions of another crate that call intrinsics with a body.

pub const fn mix(seed: u32, word: u32) -> u32 {
    (seed.rotate_left(5) ^ word).wrapping_mul(0x9e37_79b9)
}

pub const fn back(word: u64, by: u32) -> u64 {
    word.rotate_right(by)
}

/// The rotation of the pair's bits, as one number of twice the width.
pub const fn joined(high: u8, low: u8, by: u32) -> u8 {
    let both = (high as u16) << 8 | low as u16;
    (both.rotate_left(by) >> 8) as u8
}

pub const fn table<const N: usize>(seed: u32) -> [u32; N] {
    let mut table = [seed; N];
    let mut at = 1;
    while at < N {
        table[at] = mix(table[at - 1], at as u32);
        at += 1;
    }
    table
}

pub const fn wide(word: u128) -> [u128; 2] {
    [word.rotate_left(127), word.rotate_right(0)]
}
