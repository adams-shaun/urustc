//! Statics and functions in sections of their own. The linker gives the start and the end of
//! each section a name, by which a program finds what its parts have put there.

use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
#[derive(Debug)]
struct Entry {
    number: u32,
    function: extern "C" fn(u32) -> u32,
}

#[used]
#[unsafe(link_section = "__DATA,__entries")]
static DOUBLE: Entry = Entry {
    number: 7,
    function: double,
};
// The type and the attributes may follow.
#[used]
#[unsafe(link_section = "__DATA,__entries,regular,no_dead_strip")]
static NEXT: Entry = Entry {
    number: 41,
    function: next,
};

unsafe extern "C" {
    #[link_name = "\u{1}section$start$__DATA$__entries"]
    static START: Entry;
    #[link_name = "\u{1}section$end$__DATA$__entries"]
    static END: Entry;
}

/// Functions have a segment without writable data.
#[unsafe(link_section = "__TEXT,__kept_near")]
extern "C" fn double(number: u32) -> u32 {
    COUNTER.fetch_add(1, Ordering::Relaxed);
    number * 2
}

#[unsafe(link_section = "__TEXT,__kept_near,regular,pure_instructions")]
extern "C" fn next(number: u32) -> u32 {
    COUNTER.fetch_add(10, Ordering::Relaxed);
    number + 1
}

/// Only the size of a section of zeros is in the file.
#[unsafe(link_section = "__DATA,__zeros,zerofill")]
static COUNTER: AtomicU32 = AtomicU32::new(0);

#[unsafe(link_section = "__TEXT,__cstring,cstring_literals")]
static TEXT: [u8; 6] = *b"among\0";

#[unsafe(link_section = "__DATA, __spaced, regular")]
static SPACED: u8 = 3;

#[cfg(one_word)]
#[unsafe(link_section = ".mine")]
static WRONG: u8 = 1;
#[cfg(no_section)]
#[unsafe(link_section = "__DATA,")]
static WRONG: u8 = 1;
#[cfg(long_section)]
#[unsafe(link_section = "__DATA,__the_entries_of_mine")]
static WRONG: u8 = 1;
#[cfg(unknown_type)]
#[used]
#[unsafe(link_section = "__DATA,__mine,ordinary")]
static WRONG: u8 = 1;
#[cfg(unknown_attribute)]
#[used]
#[unsafe(link_section = "__DATA,__mine,regular,kept")]
static WRONG: u8 = 1;
#[cfg(other_type)]
#[used]
#[unsafe(link_section = "__DATA,__entries,cstring_literals")]
static WRONG: u8 = 1;
#[cfg(data_of_zeros)]
#[used]
#[unsafe(link_section = "__DATA,__mine,zerofill")]
static WRONG: u8 = 1;

fn main() {
    let entries = unsafe {
        let (start, end) = (&raw const START, &raw const END);
        std::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let mut numbers: Vec<(u32, u32)> = entries
        .iter()
        .map(|entry| (entry.number, (entry.function)(entry.number)))
        .collect();
    numbers.sort_unstable();
    println!("{numbers:?} {}", COUNTER.load(Ordering::Relaxed));
    let near = (double as extern "C" fn(u32) -> u32 as usize)
        .abs_diff(next as extern "C" fn(u32) -> u32 as usize);
    println!("{} {SPACED}", near < 4096);
    println!("{}", std::str::from_utf8(&TEXT[..5]).unwrap());
}
