//! The lifetime bounds of a library's declarations bind its clients: those of
//! a type that has no lifetimes itself, and those that a constraint writes.

use bounds::{Kept, Lasting, Load, Shelf, Source, keep};
use std::any::Any;

struct Owned(u8);

impl Load for Owned {
    type Out = u8;
    fn load(self) -> u8 {
        self.0
    }
}

impl Lasting for Owned {}

struct Borrowed<'a>(&'a u8);

impl<'a> Load for Borrowed<'a> {
    type Out = &'a u8;
    fn load(self) -> &'a u8 {
        self.0
    }
}

struct Local<'a>(&'a u8);

impl Source for Local<'_> {
    type Item = Owned;
}

/// `T: Lasting` implies the bound of the library's supertrait.
fn lasting<T: Lasting>(value: T) -> Box<dyn Any> {
    Box::new(value.load())
}

#[cfg(named)]
struct Named<T>(Kept<T>);

#[cfg(implementation)]
impl<'a> Lasting for Borrowed<'a> {}

struct Other<'a>(&'a u8);

impl<'a> Source for Other<'a> {
    #[cfg(not(item))]
    type Item = Borrowed<'static>;
    #[cfg(item)]
    type Item = Borrowed<'a>;
}

fn all(number: &u8) {
    println!("{:?}", Kept::new(1u8).any().downcast_ref::<u8>());
    println!("{:?}", keep(Owned(2)).downcast_ref::<u8>());
    println!("{:?}", keep(Borrowed(&3)).downcast_ref::<&u8>());
    println!("{:?}", lasting(Owned(4)).downcast_ref::<u8>());
    println!("{}", Shelf::<Borrowed>(&5).0);
    println!("{} {}", Local(number).0, Other(number).0);

    #[cfg(constructed)]
    let _ = Kept(number);
    #[cfg(constrained)]
    let _ = Shelf::<Borrowed>(number);
    #[cfg(called)]
    let _ = keep(Borrowed(number));
}

fn main() {
    all(&6);
}
