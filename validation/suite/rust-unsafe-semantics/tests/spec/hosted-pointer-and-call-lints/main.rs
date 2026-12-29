#![deny(warnings)]
#![cfg_attr(forbidden, forbid(undropped_manually_drops))]
#![allow(unexpected_cfgs)]

use std::cell::{Cell, UnsafeCell};
use std::marker::PhantomData;
use std::mem::{self, ManuallyDrop};
use std::ptr;

struct Loud(u8);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn count() -> u8 {
    println!("count");
    1
}

// What a call does to a value for which it does nothing.
fn destroy(which: u8) {
    let loud = Loud(which);
    #[expect(dropping_references)]
    drop(&loud);
    #[expect(forgetting_references)]
    mem::forget(&loud);
    #[expect(dropping_copy_types)]
    drop((which, 'a'));
    #[expect(forgetting_copy_types)]
    mem::forget(which);
    // The usual way to give an arm the type `()`.
    match which {
        1 => drop(count()),
        _ => (),
    }
    drop(loud);
    mem::forget(Loud(9));

    let mut kept = ManuallyDrop::new(Loud(which + 10));
    #[cfg(undropped_place)]
    unsafe {
        ptr::drop_in_place(&raw mut kept)
    };
    unsafe { ManuallyDrop::drop(&mut kept) };
    // The wrapper in a tuple is another type.
    drop((ManuallyDrop::new(Loud(7)),));
    #[cfg(undropped)]
    drop(ManuallyDrop::new(Loud(8)));
    #[cfg(forbidden)]
    #[allow(undropped_manually_drops)]
    drop(ManuallyDrop::new(Loud(8)));
}

fn is_same<T>(a: &T, b: &T) -> bool {
    // A parameter may stand for an enum.
    mem::discriminant(a) == mem::discriminant(b)
}

const BROKEN: &[u8] = b"a\xff";

fn text() {
    #[expect(invalid_from_utf8)]
    let broken = std::str::from_utf8(BROKEN);
    #[expect(invalid_from_utf8)]
    let array = std::str::from_utf8(&[b'a', 0xc0]);
    let mut changed = b"a\xff";
    println!("{:?}", std::str::from_utf8(changed).is_err());
    changed = b"ab";
    println!("{} {}", broken.is_err(), array.is_err());
    println!("{}", unsafe { std::str::from_utf8_unchecked(changed) });
    #[cfg(unchecked)]
    println!("{}", unsafe { std::str::from_utf8_unchecked(b"\xff") });
}

struct Wrapper<T>(UnsafeCell<T>, PhantomData<T>);

struct Partly {
    cell: Cell<u32>,
    plain: u32,
}

// Everything in the type is in a cell, so a write is right.
fn slot<T>(wrapper: &Wrapper<T>) -> *mut T {
    unsafe { &mut *(wrapper as *const Wrapper<T> as *mut T) }
}

fn pointers() {
    let wrapper = Wrapper(UnsafeCell::new(1u32), PhantomData);
    unsafe { *slot(&wrapper) += 1 };
    println!("{}", unsafe { *wrapper.0.get() });

    let partly = Partly {
        cell: Cell::new(3),
        plain: 4,
    };
    let of_partly = &partly;
    // Through the cell alone, or to read.
    unsafe { *(&of_partly.cell as *const Cell<u32> as *mut u32) = 5 };
    let read = unsafe { &*(of_partly as *const Partly as *mut Partly) };
    println!("{} {}", read.cell.get(), read.plain);
    #[cfg(unique)]
    unsafe {
        (*(&mut *(of_partly as *const Partly as *mut Partly))).plain = 1
    };

    let number = 7u32;
    let shared = &number;
    let pointer = shared as *const u32 as *mut u32;
    println!("{}", unsafe { *pointer });
    #[cfg(unique_let)]
    let _unique = unsafe { &mut *pointer };
    #[cfg(written)]
    unsafe {
        *pointer.cast::<u32>() = 1
    };
    #[cfg(compound)]
    unsafe {
        *(ptr::from_ref(shared).cast_mut()) += 1
    };
    #[cfg(method_written)]
    unsafe {
        ptr::write(pointer, 1)
    };
    #[cfg(transmuted)]
    let _unique: &mut u32 = unsafe { mem::transmute(shared) };

    // A part of something larger says nothing of what is behind it.
    let bytes = [1u8, 0, 0, 0, 0, 0, 0, 0];
    let first = &bytes[0];
    let whole = &raw const *(first as *const u8 as *const [u8; 8]);
    let half = unsafe { &*(&bytes as *const [u8; 8] as *const [u8; 4]) };
    println!("{} {}", ptr::eq(whole, &bytes), half.len());
    #[cfg(bigger)]
    println!(
        "{}",
        unsafe { &*(shared as *const u32 as *const [u32; 2]) }[0]
    );
    #[cfg(unlimited)]
    println!("{}", unsafe { &*(&bytes as *const _ as *const [u8; 9]) }[0]);
}

fn nulls() {
    let null = ptr::null::<(u8, u16)>();
    // Only an address, and a type without a size.
    let field = &raw const *ptr::null::<u16>();
    let empty: () = unsafe { *ptr::null() };
    let none: [Loud; 0] = unsafe { ptr::read(ptr::null::<[Loud; 0]>()) };
    println!(
        "{} {} {empty:?} {}",
        null.is_null(),
        field.is_null(),
        none.len()
    );
    #[cfg(null)]
    println!("{}", unsafe { *ptr::null::<u16>() });
    #[cfg(null_let)]
    println!("{}", unsafe { ptr::read(null.cast::<u8>()) });
    #[cfg(null_field)]
    println!("{:?}", unsafe { &raw const (*(0 as *const (u8, u16))).1 });
}

fn main() {
    destroy(1);
    println!(
        "{} {}",
        is_same(&Some(1), &Some(2)),
        is_same(&Some(1), &None)
    );
    #[cfg(variant)]
    println!("{}", mem::discriminant(&1u8) == mem::discriminant(&2));
    #[cfg(of_reference)]
    println!("{:?}", mem::discriminant(&&Some(1)));
    text();
    pointers();
    nulls();
}
