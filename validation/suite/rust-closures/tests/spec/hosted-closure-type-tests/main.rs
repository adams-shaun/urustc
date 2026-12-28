//! A closure knows from its inputs what the function around it does not:
//! `&'b T::Item<'a>` tells that the item outlives `'b`. Which of `'a` and
//! `'b` is then `'static` the closure can't say, and leaves it to the
//! function, which only knows the declared bound.

use std::any::{Any, type_name};

trait Shelf {
    type Item<'a>: Copy + 'a;

    fn first(&self) -> Self::Item<'static>;
}

struct Words(&'static str);

impl Shelf for Words {
    type Item<'a> = &'a str;

    fn first(&self) -> &'static str {
        self.0.split(' ').next().unwrap_or_default()
    }
}

/// Takes no value that borrows from anything.
fn keep<T: 'static>(_: T) -> &'static str {
    type_name::<T>()
}

fn outlives<'b, T: 'b>(_: T, _: &'b u8) -> bool {
    true
}

/// The lifetimes of both items are for the function to choose.
fn inferred<S: Shelf>() -> &'static str {
    let kept = |item, _other| keep(item);
    kept(None::<S::Item<'_>>, &None::<S::Item<'_>>)
}

/// The test passes two closures on its way.
fn nested<S: Shelf>() -> &'static str {
    let outer = |item, _other| {
        let inner = |item, _other| keep(item);
        inner(item, &None::<S::Item<'_>>)
    };
    outer(None::<S::Item<'_>>, &None::<S::Item<'_>>)
}

/// `'a` is not `'static`, and outlives `'b` by a clause of the function.
fn given<'a: 'b, 'b, S: Shelf>(item: S::Item<'a>, other: &S::Item<'a>, short: &'b u8) -> bool {
    let test = |item: S::Item<'a>, _other: &S::Item<'a>| outlives::<'b, _>(item, short);
    test(item, other)
}

#[cfg(borrowed)]
fn borrowed<'a, S: Shelf>(item: S::Item<'a>) -> &'static str {
    let kept = |item, _other| keep(item);
    kept(Some(item), &None::<S::Item<'_>>)
}

#[cfg(unrelated)]
fn unrelated<'a, 'b, S: Shelf>(item: S::Item<'a>, other: &S::Item<'a>, short: &'b u8) -> bool {
    let test = |item: S::Item<'a>, _other: &S::Item<'a>| outlives::<'b, _>(item, short);
    test(item, other)
}

fn main() {
    let words = Words("one two");
    println!("{} {}", inferred::<Words>(), nested::<Words>());
    println!("{}", given::<Words>(words.first(), &"other", &1));
    println!("{} {}", words.first(), keep(words.0.type_id()));
}
