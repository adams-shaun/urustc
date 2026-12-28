//! Declarations with lifetime bounds.

use std::any::Any;

pub trait Load {
    type Out;
    fn load(self) -> Self::Out;
}

pub struct Kept<T: 'static>(pub T);

impl<T> Kept<T> {
    pub fn new(value: T) -> Kept<T> {
        Kept(value)
    }

    pub fn any(&self) -> &dyn Any {
        &self.0
    }
}

pub struct Shelf<T: Load<Out: 'static>>(pub T::Out);

pub fn keep<T: Load<Out: 'static>>(value: T) -> Box<dyn Any> {
    Box::new(value.load())
}

pub trait Lasting: Load<Out: 'static> {}

pub trait Source {
    type Item: Load<Out: 'static>;
}

pub trait Family {
    type Loaded<'a>: Load<Out = &'static u8>;
    type Limited<'a>: Load<Out: 'static>;
    fn lend<'a>(number: &'a u8) -> Self::Loaded<'a>;
}

pub fn kept<F: Family>(number: &u8) -> &'static u8 {
    F::lend(number).load()
}

pub trait Make {
    fn make<'a>(number: &'a u8) -> impl Load<Out = &'static u8>;
    fn limit<'a>(number: &'a u8) -> impl Load<Out: 'static>;
}
