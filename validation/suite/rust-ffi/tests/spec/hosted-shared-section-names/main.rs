//! Linkers join the sections of one name. In an object each needs flags of its
//! own: a function, a constant and a variable of one name are in three.

use std::hint::black_box;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[unsafe(link_section = ".shared")]
#[inline(never)]
fn next(x: u32) -> u32 {
    COUNT.fetch_add(1, Relaxed);
    x + *black_box(&STEP)
}

#[unsafe(link_section = ".shared")]
static STEP: u32 = 10;

#[unsafe(link_section = ".shared")]
static COUNT: AtomicU32 = AtomicU32::new(3);

#[unsafe(link_section = ".text")]
static BESIDE_CODE: [u8; 3] = [7, 8, 9];

#[unsafe(link_section = ".data")]
#[inline(never)]
fn beside_data() -> u32 {
    11
}

// The dynamic linker writes this address before the program starts.
#[unsafe(link_section = ".addresses")]
static ADDRESS: &AtomicU32 = &COUNT;

// The object stores only the size of sections with such a name.
#[unsafe(link_section = ".bss.table")]
static mut TABLE: [u64; 1 << 20] = [0; 1 << 20];

#[unsafe(link_section = ".bss.zero")]
static ZERO: u32 = 0;

// Programs that read notes find them by the type of the section.
#[unsafe(link_section = ".note.example")]
static NOTE: [u32; 5] = [4, 4, 1, 0x657375, 5];

#[cfg(VALUE)]
#[unsafe(link_section = ".bss.value")]
#[used]
static VALUE: u32 = 1;

#[cfg(POINTER)]
#[unsafe(link_section = ".bss.pointer")]
#[used]
static POINTER: &u32 = &0;

#[cfg(CODE)]
#[unsafe(link_section = ".bss.code")]
#[unsafe(no_mangle)]
fn code() {}

fn main() {
    println!("{} {}", black_box(next)(1), next(2));
    println!("{} {}", COUNT.load(Relaxed), ADDRESS.load(Relaxed));
    println!("{:?} {}", black_box(&BESIDE_CODE), beside_data());
    let table = black_box(&raw mut TABLE).cast::<u64>();
    unsafe { *table.add(9) = 6 };
    println!(
        "{} {}",
        unsafe { *table.add(9) + *table.add(10) },
        black_box(&ZERO)
    );
    println!("{:?}", black_box(&NOTE));
}
