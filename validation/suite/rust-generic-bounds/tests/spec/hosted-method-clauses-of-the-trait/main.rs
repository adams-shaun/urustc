// An impl may write the method's clauses with its own types where the trait
// has `Self::Point`. Two clauses on parameters of one trait stay apart.
use std::borrow::Borrow;

trait Multiscalar {
    type Point;
    fn multiply<I, J>(scalars: I, points: J) -> Self::Point
    where
        I: IntoIterator,
        I::Item: Borrow<u32>,
        J: IntoIterator,
        J::Item: Borrow<Self::Point>;
}

#[derive(Debug, PartialEq)]
struct Edwards(u32);

impl Multiscalar for Edwards {
    type Point = Edwards;
    #[cfg(not(stricter))]
    fn multiply<I, J>(scalars: I, points: J) -> Edwards
    where
        I: IntoIterator,
        I::Item: Borrow<u32>,
        J: IntoIterator,
        J::Item: Borrow<Edwards>,
    {
        let pairs = scalars.into_iter().zip(points);
        Edwards(pairs.map(|(s, p)| s.borrow() * p.borrow().0).sum())
    }
    #[cfg(stricter)]
    fn multiply<I, J>(_: I, _: J) -> Edwards
    where
        I: IntoIterator,
        I::Item: Borrow<Edwards>,
        J: IntoIterator,
        J::Item: Borrow<Edwards>,
    {
        Edwards(0)
    }
}

fn main() {
    let points = [Edwards(5), Edwards(7)];
    println!("{:?}", Edwards::multiply([2, 3], &points));
    println!("{:?}", Edwards::multiply(&[1, 1], points));
}
