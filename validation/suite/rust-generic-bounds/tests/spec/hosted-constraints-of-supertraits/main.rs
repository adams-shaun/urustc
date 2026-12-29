//! `trait Stored: Load<Out: 'static>` promises that what a `Stored` loads
//! borrows nothing. A bound `T: Stored` implies it, unless the bound also says
//! what the type is: `T: Stored<Out = X>` is well-formed only if `X:
//! 'static`. An object type states its `Out` freely, but a use of a member of
//! `Stored` on it does not.

use std::any::Any;

trait Load {
    type Out;
    fn load(&self) -> Self::Out;
}

trait Stored: Load<Out: 'static> {
    fn keep(&self) -> Box<dyn Any> {
        Box::new(self.load())
    }
}

trait Kind: Load<Out: 'static> {
    const KIND: u8 = 7;
}

/// The lifetime can be a parameter.
trait Within<'a>: Load<Out: 'a> {
    fn within(&self) -> Self::Out {
        self.load()
    }
}

struct Number(u32);

impl Load for Number {
    type Out = u32;
    fn load(&self) -> u32 {
        self.0
    }
}
impl Stored for Number {}
impl Kind for Number {}

struct Text<'t>(&'t str);

impl<'t> Load for Text<'t> {
    type Out = &'t str;
    fn load(&self) -> &'t str {
        self.0
    }
}
impl<'t: 'a, 'a> Within<'a> for Text<'t> {}

/// `Stored` implies that `T::Out` is `'static`, and then `V` is.
fn keep<T: Stored<Out = V>, V>(value: &T) -> Box<dyn Any> {
    value.keep()
}

fn object<V: 'static>(value: &dyn Stored<Out = V>) -> Box<dyn Any> {
    value.keep()
}

/// The object of a supertrait's method alone needs no `'static`.
fn load<'x>(value: &dyn Stored<Out = &'x str>) -> &'x str {
    value.load()
}

fn within<'x: 'y, 'y>(value: &dyn Within<'y, Out = &'x str>) -> &'x str {
    value.within()
}

fn kind<T: Kind>(_: &T) -> u8 {
    T::KIND
}

#[cfg(declared)]
fn declared<'x, T: Stored<Out = &'x str>>(_: T) {}

#[cfg(called)]
fn called<'x>(value: &dyn Stored<Out = &'x str>) -> Box<dyn Any> {
    value.keep()
}

#[cfg(by_path)]
fn by_path<'x>(value: &dyn Stored<Out = &'x str>) -> Box<dyn Any> {
    Stored::keep(value)
}

#[cfg(aggregate)]
struct Cell<'x, T: Stored<Out = &'x str>>(T);

#[cfg(parameterized)]
fn parameterized<'x, 'y>(value: &dyn Within<'y, Out = &'x str>) -> &'x str {
    value.within()
}

#[cfg(constant)]
trait Labelled<'x>: Stored<Out = &'x str> {}

struct Borrowed<'x>(&'x str);

impl<'x> Load for Borrowed<'x> {
    type Out = &'x str;
    fn load(&self) -> &'x str {
        self.0
    }
}
impl Stored for Borrowed<'static> {}

fn main() {
    let owned = String::from("owned");
    let kept = [keep(&Number(3)), object(&Number(4)), Number(5).keep()];
    let kept: Vec<u32> = kept.iter().map(|k| *k.downcast_ref().unwrap()).collect();
    println!("{kept:?} {}", kind(&Number(0)));
    println!("{} {}", load(&Borrowed("fixed")), within(&Text(&owned)));
}
