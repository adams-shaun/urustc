//! A place of type `!` diverges when its value is read. `_`, `&raw` and a
//! match without a binding do not read, so the code after them runs, even
//! though the pointers lead to a value that cannot exist.

enum Void {}

struct Holder {
    never: !,
    _count: u8,
}

fn pass(never: *const !, void: *const Void, holder: *const Holder) -> u32 {
    let mut passed = 0;
    // SAFETY: the pointers are not null and aligned, and nothing is read.
    unsafe {
        let _ = *never;
        passed += 1;
        _ = *never;
        passed += 1;
        let _place = &raw const *never;
        passed += 1;
        match *never {
            _ => passed += 1,
        }
        let _ = *void;
        passed += 1;
        let _field = &raw const (*holder).never;
        passed += 1;
        let _ = (*holder).never;
        passed += 1;
    }
    passed
}

/// Here the value is read, and the function needs no other result.
#[expect(dead_code)]
fn read(never: *const !) -> ! {
    unsafe { *never }
}

#[cfg(discarded)]
fn discarded(never: *const !) -> ! {
    unsafe {
        let _ = *never;
    }
}

#[cfg(borrowed)]
fn borrowed(never: *const !) -> ! {
    unsafe {
        &*never;
    }
}

fn main() {
    let byte = 1u8;
    let place = &raw const byte;
    println!("{}", pass(place.cast(), place.cast(), place.cast()));
}
