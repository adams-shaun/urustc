//! The provider specializes for copied values.
#![feature(specialization)]
#![allow(incomplete_features)]

pub struct Copies<I>(pub I);

impl<'a, I, T: 'a> Iterator for Copies<I>
where
    I: Iterator<Item = &'a T>,
    T: Clone,
{
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.0.next().cloned()
    }

    default fn count(self) -> usize {
        self.fold(0, |count, _| count + 1)
    }
}

/// `T` is what `I` yields references to, here and above.
impl<'a, I, T: 'a> Iterator for Copies<I>
where
    I: Iterator<Item = &'a T>,
    T: Copy,
{
    fn count(self) -> usize {
        100 + self.0.count()
    }
}

pub trait Steps {
    type Step;

    fn step(&self) -> Self::Step;

    fn ahead(&self) -> usize;
}

impl<I, T> Steps for Copies<I>
where
    I: Iterator<Item = T> + Clone,
{
    type Step = Option<T>;

    fn step(&self) -> Option<T> {
        self.0.clone().next()
    }

    default fn ahead(&self) -> usize {
        usize::from(self.step().is_some()) * 8
    }
}

impl<'a, I> Steps for Copies<I>
where
    I: Iterator<Item = &'a u8> + Clone,
{
    fn ahead(&self) -> usize {
        self.step().map_or(0, |&step| usize::from(step))
    }
}
