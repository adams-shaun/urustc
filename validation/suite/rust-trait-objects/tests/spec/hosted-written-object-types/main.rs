//! An object type is checked wherever it is written, also behind a pointer,
//! in the signature of a function pointer or as an argument.

#![allow(dead_code)]

trait Makes {
    fn make() -> Self;
}

trait Counted {
    const COUNT: usize;
}

trait Shape {
    fn sides(&self) -> usize;
    /// Not for objects, and the trait still is.
    fn make() -> Self
    where
        Self: Sized;
}

struct Square;

impl Shape for Square {
    fn sides(&self) -> usize {
        4
    }

    fn make() -> Self {
        Square
    }
}

type Shapes = *const dyn Shape;
type Reader = fn(&dyn Shape) -> usize;

#[cfg(signature)]
const SIGNATURE: Option<fn(&dyn Makes)> = None;

#[cfg(pointer)]
struct Pointer {
    value: *const dyn Counted,
}

#[cfg(argument)]
static ARGUMENT: std::marker::PhantomData<Box<dyn Counted>> = std::marker::PhantomData;

/// A list of captured lifetimes has no place in an object type. The macro
/// keeps the tokens from the parser unless it is invoked.
#[allow(unused_macros)]
macro_rules! captured {
    () => {
        fn captured(_: Box<dyn (use<>) + Shape>) {}
    };
}

#[cfg(captured)]
captured!();

fn main() {
    let square = Square::make();
    let shape: Shapes = &raw const square as Shapes;
    let reader: Reader = |shape| shape.sides();
    println!("{}", reader(unsafe { &*shape }));
}
