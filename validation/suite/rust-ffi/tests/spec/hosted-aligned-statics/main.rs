//! `#[rustc_align_static(N)]` gives a static at least the alignment `N`, in
//! memory and in constant evaluation.
#![feature(static_align)]

use std::cell::Cell;

#[rustc_align_static(64)]
static BYTE: u8 = 7;
// The greatest counts, and never less than the type's own.
#[rustc_align_static(16)]
#[rustc_align_static(256)]
#[rustc_align_static(4)]
static mut COUNTER: u16 = 1;
#[rustc_align_static(1)]
static WIDE: u64 = 5;
#[rustc_align_static(128)]
static NOTHING: [u64; 0] = [];
#[rustc_align_static(0x20)]
static WORDS: [u8; 16] = [1; 16];

// Reading a wider type out of the bytes needs the stated alignment.
const FIRST: u64 = unsafe { (&raw const WORDS).cast::<u64>().read() };
#[cfg(READ_PAST)]
const SKEWED: u64 = unsafe { (&raw const WORDS).cast::<u64>().byte_add(4).read() };

thread_local! {
    #[rustc_align_static(1024)]
    static LOCAL: Cell<u8> = const { Cell::new(3) };
    #[rustc_align_static(512)]
    static LAZY: String = String::from("lazy");
}

#[cfg(ON_CONST)]
#[rustc_align_static(16)]
const NOT_STORED: u8 = 1;
#[cfg(NOT_A_POWER)]
#[rustc_align_static(24)]
static ODD: u8 = 1;
#[cfg(SUFFIXED)]
#[rustc_align_static(16u32)]
static TYPED: u8 = 1;

fn offset<T: ?Sized>(place: *const T, align: usize) -> usize {
    place.addr() % align
}

fn locals() {
    println!(
        "{} {}",
        LOCAL.with(|l| offset(l, 1024)),
        LAZY.with(|l| offset(l, 512))
    );
}

fn main() {
    unsafe { COUNTER += 1 };
    println!("{} {}", BYTE, offset(&raw const BYTE, 64));
    println!("{} {}", unsafe { COUNTER }, offset(&raw const COUNTER, 256));
    println!("{} {}", WIDE, offset(&raw const WIDE, 8));
    println!("{} {}", NOTHING.len(), offset(&raw const NOTHING, 128));
    println!("{:x} {}", FIRST, offset(&raw const WORDS, 32));
    locals();
    #[cfg(READ_PAST)]
    println!("{SKEWED}");
}
