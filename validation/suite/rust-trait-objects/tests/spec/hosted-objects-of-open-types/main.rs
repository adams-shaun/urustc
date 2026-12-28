//! A value can become a trait object before its type is known. The vtable is
//! that of the type which a later statement decides.

use std::cell::RefCell;
use std::fmt::{Debug, Display};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

trait Shape {
    fn area(&self) -> u32;
    fn grow(&mut self);
}

#[derive(Debug, Default)]
struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn grow(&mut self) {
        self.0 += 1;
    }
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn show(value: &dyn Debug) {
    println!("{value:?}");
}

#[cfg(unimplemented)]
#[derive(Default)]
struct Silent;

fn main() {
    let mut square = Default::default();
    let shape: &mut dyn Shape = &mut square;
    shape.grow();
    shape.grow();
    println!("{}", shape.area());
    let square: Square = square;
    show(&square);

    let number = "17".parse().unwrap();
    show(&number);
    let object: &dyn Display = &number;
    println!("{object}");
    let _: u64 = number;

    // Without another use, a literal is an `i32`.
    let literal = 3;
    show(&literal);

    let shared = "3".parse().unwrap();
    let pointer: Rc<dyn Debug> = Rc::new(shared);
    let _: u32 = shared;
    let inner = "4".parse().unwrap();
    let nested: Arc<RefCell<dyn Debug>> = Arc::new(RefCell::new(inner));
    let _: u8 = inner;
    let pinned = "-5".parse().unwrap();
    let place: Pin<Box<dyn Debug>> = Box::pin(pinned);
    let _: i8 = pinned;
    println!("{pointer:?} {nested:?} {place:?}");

    // The reference can come from a local, a call or a tuple.
    let mut square = Default::default();
    let reference = &mut square;
    let shape: &mut dyn Shape = reference;
    shape.grow();
    let pointer: *mut dyn Shape = &mut square;
    // SAFETY: `square` is alive, and nothing else refers to it.
    unsafe { (*pointer).grow() };
    let shape = Some(&square).unwrap() as &dyn Shape;
    println!("{}", shape.area());
    let _: Square = square;
    let pair = ("6".parse().unwrap(), "7".parse().unwrap());
    let numbers: [&dyn Debug; 2] = [&pair.0, &pair.1];
    let _: (u8, f32) = pair;
    println!("{numbers:?}");
    let print = |value| {
        let object: &dyn Debug = &value;
        println!("{object:?}");
    };
    print(Some(8));

    #[cfg(undecided)]
    {
        let value = Default::default();
        show(&value);
    }
    #[cfg(unimplemented)]
    {
        let value = Default::default();
        show(&value);
        let _: Silent = value;
    }
}
