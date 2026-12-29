//! A written `T: Unsize<U>` holds by the rule of a coercion, and says as much:
//! one element type, the traits of the object, and its lifetime.

#![feature(thin_box, unsize)]

use std::boxed::ThinBox;
use std::fmt::Debug;
use std::marker::Unsize;

/// The size of a value that unsizes to `U`.
fn bytes<U: ?Sized, T: Unsize<U>>(_: T) -> usize {
    size_of::<T>()
}

struct Tail<T: ?Sized> {
    #[allow(dead_code)]
    head: u8,
    #[allow(dead_code)]
    tail: T,
}

struct Named(&'static str);

impl Drop for Named {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Base {}

trait Shape: Base {
    fn sides(&self) -> u32;
}

impl Base for Named {}

impl Shape for Named {
    fn sides(&self) -> u32 {
        self.0.len() as u32
    }
}

fn upcast<U: ?Sized, T: Unsize<U> + ?Sized>(_: &T) {}

#[cfg(elements)]
fn refused() -> usize {
    bytes::<[u8], _>([1u16, 2])
}

#[cfg(implements)]
fn refused() -> usize {
    bytes::<dyn Debug, _>(Named("plain"))
}

#[cfg(upcast)]
fn refused(base: &dyn Base) {
    upcast::<dyn Shape, dyn Base>(base)
}

#[cfg(lifetime)]
fn refused(text: &str) -> usize {
    bytes::<dyn Debug + 'static, _>(text)
}

#[cfg(item)]
fn refused(text: &str) -> ThinBox<[&'static str]> {
    ThinBox::new_unsize([text])
}

#[cfg(boxed)]
fn refused(text: &str) -> ThinBox<dyn Debug> {
    ThinBox::new_unsize(text)
}

fn main() {
    println!("{} {}", bytes::<[u8], _>([1, 2, 3]), bytes::<[u16], _>([]));
    println!("{}", bytes::<Tail<[u16]>, _>(Tail { head: 1, tail: [2] }));
    println!("{}", bytes::<dyn Fn(u8) -> u8, _>(|n| n));
    upcast::<dyn Base, dyn Shape>(&Named("base") as &dyn Shape);

    let shape: ThinBox<dyn Shape> = ThinBox::new_unsize(Named("square"));
    println!(
        "{} {}",
        shape.sides(),
        size_of_val(&shape) == size_of::<usize>()
    );

    // A value without a size leaves only the metadata to store.
    let empty: ThinBox<[Named]> = ThinBox::new_unsize([]);
    let unit: ThinBox<dyn Debug> = ThinBox::new_unsize(());
    println!("{} {:?}", empty.len(), unit);
}
