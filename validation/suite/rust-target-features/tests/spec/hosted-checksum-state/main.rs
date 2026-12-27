//! `crc32` with a 64-bit word reads the low half of its state and clears the
//! high half, so the state stays a `u32` from one step to the next.
use std::arch::x86_64::_mm_crc32_u64;
use std::hint::black_box;

#[unsafe(no_mangle)]
#[target_feature(enable = "sse4.2")]
fn checksum(words: &[u64; 4]) -> u32 {
    let mut state = !0u32;
    state = _mm_crc32_u64(u64::from(state), words[0]) as u32;
    state = _mm_crc32_u64(u64::from(state), words[1]) as u32;
    state = _mm_crc32_u64(u64::from(state), words[2]) as u32;
    !(_mm_crc32_u64(u64::from(state), words[3]) as u32)
}

#[unsafe(no_mangle)]
#[target_feature(enable = "sse4.2")]
fn one_step(state: u64, word: u64) -> u64 {
    _mm_crc32_u64(state, word)
}

fn main() {
    let words = black_box([0xbb10_0aa0_9988_ff1f, 0x1234_5678_9abc_def0, !0, 0x0123_4567_89ab_cdef]);
    let state = black_box(0x5c8e_73a9);
    unsafe {
        println!("{:#x}", checksum(&words));
        // The high half of the state changes nothing.
        println!("{:#x}", one_step(state, words[0]));
        println!("{:#x}", one_step(state | 0xfdb9_7531 << 32, words[0]));
    }
}
