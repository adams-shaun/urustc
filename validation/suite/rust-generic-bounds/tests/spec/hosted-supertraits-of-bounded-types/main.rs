//! A supertrait applied to a type that needs the bound of an associated type.
//! The trait's own clauses are checked where the trait itself is known to
//! hold, and so is all that its associated types declare.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::ops::{Index, IndexMut};

/// What stands for an entry of a table.
trait Key: Copy + Debug {
    type Value: Debug;
    fn at(self) -> usize;
}

/// An entry, which exists for keys only.
#[derive(Debug)]
struct Entry<K: Key> {
    parent: K,
    value: K::Value,
}

trait Counted<T> {
    fn count(&self) -> T;
}

struct Pair<K: Counted<T>, T>(K, T);

type KeyOf<S> = <S as Table>::Key;

trait Table: Index<usize, Output = Entry<Self::Key>> + IndexMut<usize> {
    type Key: Key<Value = Self::Value>;
    type Value: Debug;
    fn root(&self, mut key: Self::Key) -> Self::Key {
        while self[key.at()].parent.at() != key.at() {
            key = self[key.at()].parent;
        }
        key
    }
}

/// Without the bound, or with others, nothing makes the key one.
#[cfg(unbounded)]
trait Loose: Index<usize, Output = Entry<Self::Key>> {
    type Key;
}

#[cfg(other_bound)]
trait Loose: Index<usize, Output = Entry<Self::Key>> {
    type Key: Copy + Debug;
}

/// The bound of a key's own associated type, two steps away, and a bound
/// whose argument is the trait's own.
trait Tally<T>: Into<Pair<<Self::Items as Group>::First, T>> {
    type Items: Group<First: Counted<T>>;
}

trait Group {
    type First;
}

#[cfg(unequal)]
trait Uneven: Into<Pair<Self::Item, u8>> {
    type Item: Counted<u16>;
}

/// `Self` is `Outer`, and what `Table` declares says nothing of its `Key`.
#[cfg(other_trait)]
trait Outer<S: Table>: Into<Entry<Self::Key>> {
    type Key;
}

/// A where clause and a parameter's bound are clauses too.
trait Report<S: From<Entry<Self::Of>>>
where
    Vec<Entry<Self::Of>>: Debug,
{
    type Of: Key;
    fn text(entries: Vec<Entry<Self::Of>>) -> String {
        format!("{entries:?}")
    }
}

#[derive(Clone, Copy, Debug)]
struct Id(usize);

impl Key for Id {
    type Value = &'static str;
    fn at(self) -> usize {
        self.0
    }
}

struct Names(Vec<Entry<Id>>);

impl Table for Names {
    type Key = Id;
    type Value = &'static str;
}

impl Index<usize> for Names {
    type Output = Entry<KeyOf<Names>>;
    fn index(&self, at: usize) -> &Entry<Id> {
        &self.0[at]
    }
}

impl IndexMut<usize> for Names {
    fn index_mut(&mut self, at: usize) -> &mut Entry<Id> {
        &mut self.0[at]
    }
}

fn join<S: Table>(table: &mut S, a: S::Key, b: S::Key) {
    let (a, b) = (table.root(a), table.root(b));
    table[a.at()].parent = b;
}

struct Words(BTreeMap<&'static str, u32>);

impl Counted<u32> for &'static str {
    fn count(&self) -> u32 {
        self.len() as u32
    }
}

struct Texts;

impl Group for Texts {
    type First = &'static str;
}

impl From<Words> for Pair<&'static str, u32> {
    fn from(words: Words) -> Self {
        let (word, times) = words.0.into_iter().next().unwrap();
        Pair(word, times)
    }
}

impl Tally<u32> for Words {
    type Items = Texts;
}

fn total<W: Tally<u32>>(words: W) -> u32 {
    let pair: Pair<_, _> = words.into();
    pair.0.count() * pair.1
}

struct Plain;

struct Line;

impl<K: Key> From<Entry<K>> for Line {
    fn from(_: Entry<K>) -> Line {
        Line
    }
}

impl Report<Line> for Plain {
    type Of = Id;
}

fn main() {
    let entry = |(at, value)| Entry {
        parent: Id(at),
        value,
    };
    let mut names = Names(["a", "b", "c"].into_iter().enumerate().map(entry).collect());
    join(&mut names, Id(0), Id(1));
    join(&mut names, Id(0), Id(2));
    let root = names.root(Id(0));
    println!("{:?} {}", root, names[root.at()].value);
    println!("{}", total(Words(BTreeMap::from([("three", 3)]))));
    println!("{}", <Plain as Report<Line>>::text(names.0));
}
