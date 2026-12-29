//! An impl can ask for its trait twice of smaller types. A type that is
//! known ends the search, one that is not known never does.

use std::marker::PhantomData;

trait Weight {
    const WEIGHT: u32;
}

struct Leaf;

struct Pair<A, B>(PhantomData<(A, B)>);

struct Deep<T>(PhantomData<T>);

impl Weight for Leaf {
    const WEIGHT: u32 = 1;
}

impl<A: Weight, B: Weight> Weight for Pair<A, B> {
    const WEIGHT: u32 = A::WEIGHT + B::WEIGHT;
}

trait Measured {
    fn measure() -> u32;
}

impl<T> Measured for Deep<Deep<T>>
where
    Deep<T>: Measured,
    Deep<T>: Measured,
{
    fn measure() -> u32 {
        Deep::<T>::measure() + 1
    }
}

#[cfg(not(open_argument))]
impl Measured for Deep<Leaf> {
    fn measure() -> u32 {
        100
    }
}

#[cfg(open_argument)]
fn open() -> u32 {
    Deep::<_>::measure()
}

trait Halved<T> {
    fn halved(value: T) -> u32;
}

impl Halved<Leaf> for u32 {
    fn halved(_: Leaf) -> u32 {
        1
    }
}

impl<A, B> Halved<(A, B)> for u32
where
    u32: Halved<A> + Halved<B>,
{
    fn halved((a, b): (A, B)) -> u32 {
        u32::halved(a) * 2 + u32::halved(b)
    }
}

type P2 = Pair<Leaf, Leaf>;
type P4 = Pair<P2, P2>;
type P8 = Pair<P4, P4>;
type P16 = Pair<P8, P8>;
type P32 = Pair<P16, P16>;
type P64 = Pair<P32, P32>;

fn weight<T: Weight>() -> u32 {
    T::WEIGHT
}

#[cfg(open_binary)]
fn open_binary() -> u32 {
    weight::<Pair<P64, _>>()
}

trait Counted {
    const COUNT: u32;
}

// With more conditions their number runs away at a smaller depth.
impl<T> Counted for Deep<Deep<T>>
where
    Deep<T>: Counted,
    Deep<T>: Counted,
    Deep<T>: Counted,
    Deep<T>: Counted,
    Deep<T>: Counted,
    Deep<T>: Counted,
    Deep<T>: Counted,
    Deep<T>: Counted,
{
    const COUNT: u32 = <Deep<T> as Counted>::COUNT + 8;
}

#[cfg(not(open_many))]
impl Counted for Deep<Leaf> {
    const COUNT: u32 = 1;
}

fn count<T: Counted>() -> u32 {
    T::COUNT
}

#[cfg(open_many)]
fn open_many() -> u32 {
    count::<Deep<_>>()
}

fn main() {
    println!("{} {}", weight::<P64>(), weight::<Pair<P64, P32>>());
    println!("{}", count::<Deep<Deep<Deep<Leaf>>>>());
    println!("{}", Deep::<Deep<Deep<Leaf>>>::measure());
    println!("{}", u32::halved(((Leaf, Leaf), (Leaf, (Leaf, Leaf)))));
}
