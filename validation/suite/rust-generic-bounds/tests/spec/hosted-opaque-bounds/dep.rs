//! Functions whose results' bounds name what is declared after them.

use std::cell::Cell;

pub struct Row(pub u8);

impl Row {
    pub fn keeps(&self) -> impl Fn(Cells) -> Cells {
        |cells| cells
    }

    pub fn adds<'a>(&'a self) -> impl Fn(Item) -> u16 + 'a {
        |item| u16::from(item) + u16::from(self.0)
    }

    pub fn pads(&self) -> impl Pads<LENGTH> {
        self.0
    }

    pub fn wraps(&self) -> impl Wraps<Out = Wrapped<u8>> {
        self.0
    }
}

type Cells = [Cell<u8>; LENGTH];
type Item = <Vec<u8> as IntoIterator>::Item;
const LENGTH: usize = 3;

pub trait Pads<const N: usize, const M: usize = LENGTH> {
    fn pad(&self) -> [u8; N];
    fn again(&self) -> [u8; M];
}

impl<const N: usize, const M: usize> Pads<N, M> for u8 {
    fn pad(&self) -> [u8; N] {
        [*self; N]
    }
    fn again(&self) -> [u8; M] {
        [*self + 1; M]
    }
}

pub trait Wraps {
    type Out;
    fn wrap(&self) -> Self::Out;
}

impl Wraps for u8 {
    type Out = Wrapped<u8>;
    fn wrap(&self) -> Wrapped<u8> {
        Wrapped(*self)
    }
}

#[derive(Debug)]
pub struct Wrapped<T>(T);
