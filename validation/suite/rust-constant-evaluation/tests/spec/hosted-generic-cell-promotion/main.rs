//! A borrowed constant is `'static` unless its value can hold a cell. Of a
//! type with parameters, some instance decides: a parameter that is part of
//! the value may stand for a cell.
use std::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;

struct Slot<T>(Cell<*const T>);

impl<T> Slot<T> {
    const EMPTY: Self = Slot(Cell::new(std::ptr::null()));
    const NONE: Option<Self> = None;
    const PLACE: (NonNull<Cell<T>>, PhantomData<Slot<T>>) = (NonNull::dangling(), PhantomData);
}

/// Without a value there is no cell.
fn none<T: 'static>() -> &'static Option<Slot<T>> {
    &Slot::<T>::NONE
}

/// Nor is one behind a pointer part of the value.
fn place<T: 'static>() -> &'static (NonNull<Cell<T>>, PhantomData<Slot<T>>) {
    &Slot::<T>::PLACE
}

trait Zero: Copy + 'static {
    type Wide: Copy;
    const ZERO: Self;
    const WIDE: Self::Wide;
    const BITS: usize;
}

impl Zero for u16 {
    type Wide = u32;
    const ZERO: Self = 0;
    const WIDE: u32 = 1;
    const BITS: usize = 16;
}

fn bits<T: Zero>() -> &'static usize {
    &T::BITS
}

#[cfg(cell)]
fn wrong<T: 'static>() -> &'static Slot<T> {
    &Slot::<T>::EMPTY
}

#[cfg(parameter)]
fn wrong<T: Zero>() -> &'static T {
    &T::ZERO
}

#[cfg(projection)]
fn wrong<T: Zero>() -> &'static T::Wide {
    &T::WIDE
}

#[cfg(constant)]
impl<T: 'static> Slot<T> {
    const SHARED: &'static Self = &Slot(Cell::new(std::ptr::null()));
}

fn main() {
    println!("{} {}", none::<u8>().is_none(), place::<u32>().0.addr());
    println!("{} {}", Slot::<u8>::EMPTY.0.get().is_null(), bits::<u16>());
    println!("{} {}", u16::ZERO, u16::WIDE);
}
