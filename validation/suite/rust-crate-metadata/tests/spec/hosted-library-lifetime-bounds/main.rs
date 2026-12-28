//! The lifetime bounds of a library's declarations bind its clients: those of
//! a type that has no lifetimes itself, and those that a constraint writes.

#![allow(refining_impl_trait)]

use bounds::{Family, Kept, Lasting, Load, Make, Shelf, Source, keep, kept};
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

/// Generic associated types and methods that return `impl Trait` too.
impl Family for Owned {
    #[cfg(not(family))]
    type Loaded<'a> = Borrowed<'static>;
    #[cfg(family)]
    type Loaded<'a> = Borrowed<'a>;

    #[cfg(not(constraint))]
    type Limited<'a> = Borrowed<'static>;
    #[cfg(constraint)]
    type Limited<'a> = Borrowed<'a>;

    #[cfg(not(family))]
    fn lend<'a>(_: &'a u8) -> Borrowed<'static> {
        Borrowed(&7)
    }
    #[cfg(family)]
    fn lend<'a>(number: &'a u8) -> Borrowed<'a> {
        Borrowed(number)
    }
}

impl Make for Owned {
    #[cfg(not(method))]
    fn make<'a>(_: &'a u8) -> Borrowed<'static> {
        Borrowed(&8)
    }
    #[cfg(method)]
    fn make<'a>(number: &'a u8) -> Borrowed<'a> {
        Borrowed(number)
    }

    #[cfg(not(limit))]
    fn limit<'a>(_: &'a u8) -> Owned {
        Owned(9)
    }
    #[cfg(limit)]
    fn limit<'a>(number: &'a u8) -> Borrowed<'a> {
        Borrowed(number)
    }
}

fn all(number: &u8) {
    println!("{:?}", Kept::new(1u8).any().downcast_ref::<u8>());
    println!("{:?}", keep(Owned(2)).downcast_ref::<u8>());
    println!("{:?}", keep(Borrowed(&3)).downcast_ref::<&u8>());
    println!("{:?}", lasting(Owned(4)).downcast_ref::<u8>());
    println!("{}", Shelf::<Borrowed>(&5).0);
    println!("{} {}", Local(number).0, Other(number).0);
    println!("{} {}", kept::<Owned>(number), Owned::make(number).load());
    Owned::limit(number).load();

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
