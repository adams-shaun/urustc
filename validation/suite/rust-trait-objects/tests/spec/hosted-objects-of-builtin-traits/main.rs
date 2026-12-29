//! `Unsize`, `Tuple` and `Pointee` say what the compiler knows of a type. An
//! object of a trait below them would not have it any more, so there is none.

#![feature(unsize, tuple_trait, ptr_metadata)]

use std::marker::{Tuple, Unsize};
use std::ptr::Pointee;

trait Numbers: Unsize<[i32]> {
    fn numbers(&self) -> &[i32];
}

impl<const N: usize> Numbers for [i32; N] {
    fn numbers(&self) -> &[i32] {
        self
    }
}

trait Row: Tuple {
    fn width(&self) -> usize;
}

impl Row for (u8, u16) {
    fn width(&self) -> usize {
        2
    }
}

/// The items of an object's trait may have them.
trait Store {
    type Item: Pointee<Metadata = ()>;

    fn first(&self) -> Self::Item;
}

impl Store for Vec<u32> {
    type Item = u32;

    fn first(&self) -> u32 {
        self[0]
    }
}

fn sum(list: &impl Numbers) -> i32 {
    list.numbers().iter().sum()
}

/// `dyn Numbers: Unsize<[i32]>` would make a slice of the table's address.
#[cfg(unsize)]
fn wrong(list: &dyn Numbers) -> usize {
    list.numbers().len()
}

#[cfg(through)]
mod through {
    trait Below: super::Numbers {}
    fn wrong(_: &dyn Below) {}
}

#[cfg(tuple)]
fn wrong(row: &dyn Row) -> usize {
    row.width()
}

#[cfg(pointee)]
mod pointee {
    trait Thin: std::ptr::Pointee<Metadata = ()> {}
    fn wrong(_: &dyn Thin) {}
}

fn main() {
    println!("{} {}", sum(&[1, 2, 3]), (1u8, 2u16).width());
    let store: &dyn Store<Item = u32> = &vec![5, 6];
    println!("{}", store.first());
}
