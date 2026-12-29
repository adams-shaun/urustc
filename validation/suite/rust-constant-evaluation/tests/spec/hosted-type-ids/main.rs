//! A constant can compare `TypeId`s, each made of the words of one type.
#![feature(const_cmp, const_trait_impl)]
#![allow(dead_code)]

use std::any::TypeId;
use std::mem::transmute;

type Words = [*const (); 16 / size_of::<usize>()];

const BYTE: TypeId = TypeId::of::<u8>();
const TEXT: TypeId = TypeId::of::<str>();

const fn is<T: ?Sized + 'static>(id: TypeId) -> bool {
    id == TypeId::of::<T>()
}

const SAME: (bool, bool, bool) = (is::<u8>(BYTE), is::<u8>(TEXT), BYTE == BYTE);

/// All words of another one, one at a time.
const COPIED: bool = unsafe {
    let from: Words = transmute(TEXT);
    let mut to: Words = transmute(BYTE);
    let mut i = 0;
    while i < to.len() {
        to[i] = from[i];
        i += 1;
    }
    is::<str>(transmute(to))
};

struct Three([u8; if is::<u8>(BYTE) { 3 } else { 5 }]);

#[cfg(NUMBER)]
const A: bool = unsafe { transmute::<u128, TypeId>(5) } == BYTE;
#[cfg(OTHER)]
const B: bool = {
    let unit: *const () = &();
    let id: TypeId = unsafe { transmute([unit; 16 / size_of::<usize>()]) };
    id == id
};
#[cfg(MIXED)]
const C: bool = unsafe {
    let mut words: Words = transmute(BYTE);
    words[0] = transmute::<TypeId, Words>(TEXT)[0];
    is::<u8>(transmute(words))
};
#[cfg(SWAPPED)]
const D: bool = unsafe {
    let mut words: Words = transmute(BYTE);
    words.swap(0, 1);
    is::<u8>(transmute(words))
};

fn main() {
    println!("{SAME:?} {COPIED} {}", size_of::<Three>());
}
