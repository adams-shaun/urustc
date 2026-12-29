//! The clause `F: Fn(&Batch<T>)` holds for every lifetime of the reference, and
//! no one checks where it is written that `Batch<T>` is a type. Those who call
//! `F` or write a closure for it do.

use std::fmt::Debug;

trait Unit: Debug {
    const SIZE: usize;
}

impl Unit for u8 {
    const SIZE: usize = 1;
}

#[derive(Debug)]
struct Batch<T: Unit>(Vec<T>);

/// `T: Unit` isn't said here: nothing in this function makes a `Batch<T>`.
struct Watchers<T, F: Fn(&Batch<T>) -> usize> {
    first: Option<T>,
    all: Vec<F>,
}

fn watch<T, F: Fn(&Batch<T>) -> usize>(first: T, watcher: F) -> Watchers<T, F> {
    Watchers {
        first: Some(first),
        all: vec![watcher],
    }
}

/// The inputs of `F` are one argument of its trait, so `&u8` is enough.
fn beside<T, F>(_: T, watcher: F) -> F
where
    F: Fn(&u8, Option<Batch<T>>) -> usize,
{
    watcher
}

impl<T: Unit, F: Fn(&Batch<T>) -> usize> Watchers<T, F> {
    fn report(mut self) -> usize {
        let batch = Batch(self.first.take().into_iter().collect());
        self.all.iter().map(|watcher| watcher(&batch)).sum()
    }
}

/// Without a lifetime in the arguments, they are checked here.
#[cfg(beside)]
fn alone<T, F: Fn(Batch<T>)>(_: T, _: F) {}

/// The output is an argument of its own.
#[cfg(output)]
fn alone<T, F: Fn(&T) -> Batch<T>>(_: T, _: F) {}

/// The closure's input is a `Batch<char>`.
#[cfg(closure)]
fn alone() -> usize {
    watch('a', |_| 1).all.len()
}

/// The call's argument is an `Option<Batch<T>>`.
#[cfg(passed)]
fn alone<T, F: Fn(&u8, Option<Batch<T>>) -> usize>(_: T, watcher: F) -> usize {
    watcher(&1, None)
}

fn main() {
    let watchers = watch(7u8, |batch| {
        println!("{batch:?}");
        batch.0.len() + u8::SIZE
    });
    println!("{}", watchers.report());
    let count = beside(3u8, |step, batch| {
        usize::from(*step) + batch.map_or(0, |batch| batch.0.len())
    });
    println!("{}", count(&4, Some(Batch(vec![1, 2]))));
}
