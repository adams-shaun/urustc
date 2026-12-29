//! Constant functions with unsafe code, some of them wrong.
use std::ptr;

#[repr(C, align(4))]
pub struct Aligned(pub [u8; 4]);

pub const fn sum(all: &[u32]) -> usize {
    let start = all.as_ptr();
    let (mut at, mut total) = (0, 0);
    while at < all.len() {
        total += unsafe { *start.add(at) as usize };
        at += 1;
    }
    total
}

pub const fn aligned(bytes: &Aligned) -> usize {
    unsafe { *ptr::from_ref(bytes).cast::<u32>() as usize }
}

/// Wrong: the referent is gone.
pub const fn expired() -> usize {
    let kept: *const usize;
    {
        let x = 5;
        kept = &x;
    }
    unsafe { *kept }
}

/// Wrong for every `T`.
pub const fn kept<T: Copy>(value: T) -> T {
    let kept;
    {
        let copy = value;
        kept = ptr::from_ref(&copy);
    }
    unsafe { kept.read() }
}

/// Wrong: only a multiple of 4 is an address of a `u32`.
pub const fn wide(bytes: &[u8; 4]) -> usize {
    unsafe { *ptr::from_ref(bytes).cast::<u32>() as usize }
}
