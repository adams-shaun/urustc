//! A borrowed `const` block is a borrowed constant, so the borrow is
//! `'static` whatever computes the value. The value may not need drop or
//! hold a cell, and a type parameter could stand for a type with one.
use std::cell::Cell;
use std::marker::PhantomData;

struct Link<T>(*const T, PhantomData<Cell<T>>);

impl<T> Link<T> {
    const fn null() -> Self {
        Link(std::ptr::null(), PhantomData)
    }
}

const fn squares<const N: usize>() -> [usize; N] {
    let mut all = [0; N];
    let mut i = 0;
    while i < N {
        all[i] = i * i;
        i += 1;
    }
    all
}

fn table<const N: usize>() -> &'static [usize] {
    &const { squares::<N>() }
}

fn link<T: 'static>() -> &'static Link<T> {
    &const { Link::null() }
}

fn size<T>() -> &'static usize {
    &const { size_of::<T>().wrapping_mul(2) }
}

struct Slot<T>(Cell<*const T>);

impl<T> Slot<T> {
    const EMPTY: Self = Slot(Cell::new(std::ptr::null()));
    const NONE: Option<Self> = None;
}

/// Without a value there is no cell.
fn none<T: 'static>() -> &'static Option<Slot<T>> {
    &Slot::<T>::NONE
}

trait Zero: Copy + 'static {
    const ZERO: Self;
}

impl Zero for u16 {
    const ZERO: Self = 0;
}

fn zero<T: Zero>() -> (T, &'static Option<T>) {
    (T::ZERO, &const { None })
}

#[cfg(cell)]
fn wrong() -> &'static Cell<u8> {
    &const { Cell::new(1) }
}

#[cfg(generic_cell)]
fn wrong<T: 'static>() -> &'static Slot<T> {
    &Slot::<T>::EMPTY
}

#[cfg(generic_value)]
fn wrong<T: Zero>() -> &'static T {
    &const { T::ZERO }
}

#[cfg(destructor)]
fn wrong<T: 'static>() -> &'static Vec<T> {
    &const { Vec::new() }
}

fn main() {
    println!("{:?} {:?}", table::<4>(), table::<6>());
    println!("{}", link::<String>().0.is_null());
    println!("{} {}", size::<u16>(), size::<[u64; 3]>());
    println!("{} {:?}", none::<u8>().is_none(), zero::<u16>());
    println!("{}", Slot::<u8>::EMPTY.0.get().is_null());
    let kept;
    {
        kept = &const { u8::MAX.wrapping_add(3) };
    }
    println!("{kept}");
}
