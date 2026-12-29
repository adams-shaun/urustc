//! A generic associated type has its `[const]` bounds only where the
//! `[const]` bounds on its own parameters hold.

#![feature(const_trait_impl)]

const trait Measure {
    fn measure() -> usize;
}

const trait Shelf {
    type Row<U>: [const] Measure
    where
        U: [const] Measure;
}

const trait Rack {
    type Slot<U: [const] Measure>: [const] Measure;
}

struct Wood;
struct Planks<U>(U);

const impl Measure for u8 {
    fn measure() -> usize {
        1
    }
}

impl Measure for u16 {
    fn measure() -> usize {
        std::env::args().count() + 1
    }
}

const impl<U: [const] Measure> Measure for Planks<U> {
    fn measure() -> usize {
        10 * U::measure()
    }
}

const impl Shelf for Wood {
    type Row<U>
        = Planks<U>
    where
        U: [const] Measure;
}

const impl Rack for Wood {
    type Slot<U: [const] Measure> = Planks<Planks<U>>;
}

const fn row<S: [const] Shelf, U: [const] Measure>() -> usize {
    S::Row::<U>::measure()
}

const fn slot<R: [const] Rack, U: [const] Measure>() -> usize {
    <R as Rack>::Slot::<U>::measure() + R::Slot::<u8>::measure()
}

// At run time a plain bound is enough.
fn at_run_time<S: Shelf, U: Measure>() -> usize {
    S::Row::<U>::measure()
}

#[cfg(parameter)]
const fn plain<S: [const] Shelf, U: Measure>() -> usize {
    S::Row::<U>::measure()
}

#[cfg(concrete)]
const fn plain<S: [const] Shelf>() -> usize {
    S::Row::<u16>::measure()
}

#[cfg(inline)]
const fn plain<R: [const] Rack, U: Measure>() -> usize {
    R::Slot::<U>::measure()
}

fn main() {
    const ROW: usize = row::<Wood, u8>();
    const SLOT: usize = slot::<Wood, u8>();
    println!("{ROW} {SLOT} {}", at_run_time::<Wood, u16>());
    println!("{}", size_of::<Planks<u8>>() + size_of_val(&Planks(1u16).0));
}
