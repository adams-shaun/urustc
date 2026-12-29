//! A constant can allocate while it is evaluated. It gives the memory back or
//! makes it global; no allocation is left when the value is known.

#![feature(core_intrinsics, const_heap)]
#![allow(internal_features)]

use std::intrinsics::{const_allocate, const_deallocate, const_make_global};

/// Counts in memory of its own.
const fn sum(limit: u32) -> u32 {
    unsafe {
        let total = const_allocate(4, 4) as *mut u32;
        *total = 0;
        let mut n = 0;
        while n < limit {
            n += 1;
            *total += n;
        }
        let result = *total;
        const_deallocate(total as *mut u8, 4, 4);
        result
    }
}

const SUM: u32 = sum(4);

const GLOBAL: &u32 = unsafe {
    let memory = const_allocate(4, 4) as *mut u32;
    *memory = SUM + 1;
    const_make_global(memory as *mut u8);
    &*memory
};

#[cfg(kept)]
const REFUSED: &u32 = unsafe {
    let memory = const_allocate(4, 4) as *mut u32;
    *memory = 1;
    &*memory
};

#[cfg(shape)]
const REFUSED: &u32 = unsafe {
    const_deallocate(const_allocate(4, 4), 2, 2);
    &1
};

#[cfg(late)]
const REFUSED: &u32 = unsafe {
    let memory = const_allocate(4, 4) as *mut u32;
    *memory = 1;
    const_make_global(memory as *mut u8);
    *memory = 2;
    &*memory
};

#[cfg(twice)]
const REFUSED: &u32 = unsafe {
    let memory = const_allocate(4, 4);
    const_deallocate(memory, 4, 4);
    const_deallocate(memory, 4, 4);
    &1
};

#[cfg(not(any(kept, shape, late, twice)))]
const REFUSED: &u32 = &0;

fn main() {
    println!("{SUM} {GLOBAL} {REFUSED}");

    // The running program has no such memory.
    let memory = unsafe { const_allocate(4, 4) };
    println!("{}", memory.is_null());
    unsafe { const_deallocate(memory, 4, 4) };
}
