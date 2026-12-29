//! An impl that specializes another inherits its associated type, also where
//! only an equality tells what the type names.
#![feature(specialization)]
#![allow(incomplete_features)]

struct Cloned<I>(I);

impl<'a, I, T: 'a> Iterator for Cloned<I>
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

// `Self::Item` is the `T` of the impl above, which is this one's `T`.
impl<'a, I, T: 'a> Iterator for Cloned<I>
where
    I: Iterator<Item = &'a T>,
    T: Copy,
{
    #[cfg(OVERRIDES)]
    type Item = u8;

    fn count(self) -> usize {
        100 + self.0.count()
    }
}

#[cfg(UNRELATED)]
impl<'a, I, T: 'a> Iterator for Cloned<I>
where
    I: ExactSizeIterator<Item = &'a T>,
{
    fn count(self) -> usize {
        self.0.len()
    }
}

fn main() {
    let numbers = [1, 2, 3, 4];
    let words = [String::from("a"), String::from("b")];
    println!("{}", Cloned(numbers.iter()).count());
    println!("{}", Cloned(words.iter()).count());
    println!("{:?}", Cloned(numbers.iter()).last());
    println!("{:?}", Cloned(words.iter()).next());
}
