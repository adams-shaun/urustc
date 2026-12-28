//! A path through an alias infers the alias's arguments. Whether one must
//! be sized is for the type that the alias stands for to say: a parameter
//! of an alias is `Sized` in name only.

use std::fmt::{Debug, Display};
use std::marker::PhantomData;

/// A handler of some function type, which is an object as a rule.
struct Scoped<'a, T: ?Sized> {
    call: Box<T>,
    scope: PhantomData<&'a ()>,
}

/// A handler that borrows nothing.
type Handler<T> = Scoped<'static, T>;

/// What can become a `Box<T>`.
trait IntoBox<T: ?Sized> {
    fn into_box(self) -> Box<T>;
}

impl<F, A, R> IntoBox<dyn FnMut(A) -> R> for F
where
    F: FnMut(A) -> R + 'static,
{
    fn into_box(self) -> Box<dyn FnMut(A) -> R> {
        Box::new(self)
    }
}

impl<T: ?Sized> Scoped<'static, T> {
    fn new<F: IntoBox<T>>(call: F) -> Self {
        Scoped {
            call: call.into_box(),
            scope: PhantomData,
        }
    }
}

struct Queue {
    run: Handler<dyn FnMut(u32) -> Result<(), String>>,
}

impl Queue {
    fn new(limit: u32) -> Queue {
        Queue {
            run: {
                let mut total = 0;
                Handler::new(move |n| {
                    total += n;
                    if total > limit {
                        return Err(format!("{total} is over {limit}"));
                    }
                    Ok(())
                })
            },
        }
    }
}

/// An enum with an unsized parameter, behind two aliases.
enum Slot<T: ?Sized> {
    Full(Box<T>),
    Empty,
}

type Place<T> = Slot<T>;
type Shown<T> = Place<T>;

fn slots() -> [Shown<dyn Display>; 3] {
    [Shown::Empty, Shown::Full(Box::new(7)), Place::Empty]
}

/// The parameters in another order, only one of them unsized.
struct Pair<A, B: ?Sized>(A, Box<B>);

type Swapped<X, Y> = Pair<Y, X>;

impl<A: Default, B: ?Sized> Pair<A, B> {
    fn with(value: Box<B>) -> Self {
        Pair(A::default(), value)
    }
}

fn swapped() -> Swapped<[u8], u16> {
    Swapped::with(Box::new([1, 2, 3]))
}

/// The alias's target needs this one sized.
struct Last<T>(Option<T>);

type Final<T> = Last<T>;

impl<T> Last<T> {
    fn new() -> Self {
        Last(None)
    }

    fn get(&self) -> &Option<T> {
        &self.0
    }
}

#[cfg(sized)]
fn unsized_last() -> Final<dyn Debug> {
    Final::new()
}

#[cfg(element)]
fn unsized_element() -> Swapped<u8, dyn Debug> {
    Swapped::with(Box::new(1))
}

impl<T: ?Sized> Slot<T> {
    fn value(&self) -> Option<&T> {
        match self {
            Slot::Full(value) => Some(value),
            Slot::Empty => None,
        }
    }
}

/// `T` is `dyn Debug` after the first use, so it can't be `u8` in the
/// second.
#[cfg(twice)]
fn twice() {
    let slot = Place::Empty;
    let shown: Option<&dyn Debug> = slot.value();
    let number: Option<&u8> = slot.value();
    println!("{shown:?} {number:?}");
}

#[cfg(written)]
fn written() {
    println!("{:?}", Final::<str>::new().0.is_none());
}

fn main() {
    let mut queue = Queue::new(5);
    for n in 1..4 {
        println!("{:?}", (queue.run.call)(n));
    }
    let _: PhantomData<&()> = queue.run.scope;
    for slot in slots() {
        println!("{:?}", slot.value().map(|value| value.to_string()));
    }
    let pair = swapped();
    println!("{} {:?}", pair.0, pair.1);

    let mut last = Final::new();
    {
        let shown: &dyn Debug = last.get();
        println!("{shown:?}");
    }
    last.0 = Some(4u8);
    println!("{:?}", last.get());
}
