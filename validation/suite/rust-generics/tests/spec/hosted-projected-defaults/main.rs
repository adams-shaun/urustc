//! Since Rust 1.101 the default of a type parameter may name an associated
//! type of an earlier parameter as `S::Item`. The parameter's own bounds, the
//! `where` clauses and supertraits tell which trait has it.

use std::collections::BTreeMap;

trait Source {
    type Item;

    fn get(&self) -> Self::Item;
}

impl Source for u8 {
    type Item = String;

    fn get(&self) -> String {
        format!("{self}!")
    }
}

struct Cached<S: Source, V = S::Item> {
    source: S,
    value: Option<V>,
}

impl<S: Source> Cached<S> {
    fn new(source: S) -> Self {
        Cached {
            source,
            value: None,
        }
    }

    fn get(&mut self) -> &S::Item {
        let source = &self.source;
        self.value.get_or_insert_with(|| source.get())
    }
}

struct Clause<S, V = S::Item>(S, V)
where
    S: Source;

struct Chained<I: Iterator, J: Iterator<Item = I::Item> = std::vec::IntoIter<I::Item>>(I, J);

struct Table<S: Source, M = BTreeMap<u8, S::Item>>(S, M);

enum Either<S: Source, V = S::Item> {
    Source(S),
    Value(V),
}

struct Lazy<F: FnOnce() -> u16, R = F::Output>(F, R);

trait Labeled: Source {
    type Label;

    fn label() -> Self::Label;
}

impl Labeled for u8 {
    type Label = i16;

    fn label() -> i16 {
        -3
    }
}

struct Full<S: Labeled, A = S::Item, B = S::Label>(S, A, B);

#[cfg(two_traits)]
trait Other {
    type Item;
}
#[cfg(two_traits)]
struct Ambiguous<S: Source + Other, V = S::Item>(S, V);

#[cfg(no_bound)]
struct Unbounded<S, V = S::Item>(S, V);

fn main() {
    println!("{}", Cached::new(7u8).get());
    let clause: Clause<u8> = Clause(1, String::from("clause"));
    println!("{} {}", clause.0, clause.1);
    let chained: Chained<std::ops::Range<i32>> = Chained(0..3, vec![5].into_iter());
    println!("{}", chained.0.chain(chained.1).sum::<i32>());
    let table: Table<u8> = Table(1, BTreeMap::from([(1, String::from("one"))]));
    println!("{} {:?}", table.0, table.1);
    let both: [Either<u8>; 2] = [Either::Source(1), Either::Value(String::from("value"))];
    for either in both {
        match either {
            Either::Source(source) => println!("{}", source.get()),
            Either::Value(value) => println!("{value}"),
        }
    }
    let lazy: Lazy<fn() -> u16> = Lazy(|| 3, 9);
    println!("{} {}", (lazy.0)(), lazy.1);
    let full: Full<u8> = Full(1, String::from("item"), u8::label());
    println!("{} {} {}", full.0, full.1, full.2);
}
