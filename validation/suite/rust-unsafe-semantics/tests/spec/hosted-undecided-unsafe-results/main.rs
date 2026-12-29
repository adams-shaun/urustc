#![deny(warnings)]
#![allow(unexpected_cfgs)]

use std::mem::zeroed;

union Bits<T: Copy> {
    _word: u32,
    value: T,
}

fn bits<T: Copy>() -> Bits<T> {
    Bits { _word: 0 }
}

struct Source;

impl Source {
    unsafe fn read<T>(&self) -> T {
        unsafe { zeroed() }
    }
}

#[cfg(call)]
fn call(stop: bool) {
    // The value would be one of `!`.
    if stop {
        return;
    } else {
        unsafe { zeroed() }
    };
}

#[cfg(question)]
fn question() -> Result<(), ()> {
    unsafe { zeroed::<Result<_, ()>>() }?;
    Ok(())
}

#[cfg(method)]
fn method(stop: bool) {
    match stop {
        true => return,
        false => unsafe { Source.read() },
    };
}

#[cfg(named)]
fn named(stop: bool) {
    let function = Source::read;
    if stop {
        return;
    } else {
        unsafe { function(&Source) }
    };
}

#[cfg(union_field)]
fn union_field(stop: bool) {
    if stop {
        return;
    } else {
        unsafe { bits().value }
    };
}

#[cfg(pointer)]
fn pointer(stop: bool) {
    let place = std::ptr::null();
    if stop {
        return;
    } else {
        unsafe { *place }
    };
}

fn decided(stop: bool) -> u32 {
    // Something else decides each of these types.
    let value: u32 = if stop { return 1 } else { unsafe { zeroed() } };
    let field: u32 = if stop {
        return 2;
    } else {
        unsafe { bits().value }
    };
    let read = match stop {
        true => return 3,
        false => unsafe { Source.read::<u32>() },
    };
    value + field + read
}

#[expect(never_type_fallback_flowing_into_unsafe)]
fn told(stop: bool) {
    if stop {
        return;
    } else {
        unsafe { Source.read() }
    };
}

fn main() {
    told(true);
    println!("{} {}", decided(true), decided(false));
}
