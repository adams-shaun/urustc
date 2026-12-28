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
