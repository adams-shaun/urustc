//! Results that hide types with lifetimes of their own.

use std::iter::Map;
use std::slice::Iter;

pub fn doubled() -> impl Fn(&u8) -> u8 + Copy {
    fn double(number: &u8) -> u8 {
        number * 2
    }
    double as fn(&u8) -> u8
}

pub fn added<'a>(base: &'a u8) -> impl Fn(&u8) -> u8 + use<'a> {
    let add: Box<dyn Fn(&u8) -> u8 + 'a> = Box::new(move |number| number + base);
    add
}

type Same<'a> = Map<Iter<'a, u8>, for<'r> fn(&'r u8) -> &'r u8>;

pub fn all(bytes: &[u8]) -> impl Iterator<Item = &u8> {
    let same: Same<'_> = bytes.iter().map(|byte| byte);
    same
}

pub fn pair<'a, 'b>(
    first: &'a u8,
    second: &'b u8,
) -> (impl Fn(&u8) -> u8 + use<'a>, impl Fn(&u8) -> u8 + use<'b>) {
    let one: Box<dyn Fn(&u8) -> u8 + 'a> = Box::new(move |number| number + first);
    let two: Box<dyn Fn(&u8) -> u8 + 'b> = Box::new(move |number| number + second);
    (one, two)
}

trait Store<'a> {
    type Bytes: DoubleEndedIterator<Item = &'a u8>;
    fn bytes(&'a self) -> Self::Bytes;
}

struct Kept(Vec<u8>);

impl<'a> Store<'a> for Kept {
    type Bytes = Same<'a>;
    fn bytes(&'a self) -> Same<'a> {
        self.0.iter().map(|byte| byte)
    }
}

pub struct Shelf(Kept);

impl Shelf {
    pub fn new(bytes: &[u8]) -> Shelf {
        Shelf(Kept(bytes.to_vec()))
    }

    /// The hidden type is an associated type of `Kept` at `'_`.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &u8> {
        self.0.bytes()
    }
}
