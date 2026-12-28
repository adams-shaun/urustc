// A comparison borrows what a method call on its right gives, and the call
// borrows its receiver: two loans, of which each has its own end.

use std::cell::Cell;

trait Item {
    type Key<'a>: PartialOrd
    where
        Self: 'a;
    fn key(&self) -> Self::Key<'_>;
    fn next_key(&mut self) -> Self::Key<'_>;
}

struct Named {
    name: String,
    asked: Cell<u32>,
}

impl Named {
    fn new(name: &str) -> Named {
        let (name, asked) = (name.to_string(), Cell::new(0));
        Named { name, asked }
    }
}

// (Its destructor may use the name.)
#[derive(PartialEq, PartialOrd)]
struct Key<'a>(&'a str);

impl Drop for Key<'_> {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Item for Named {
    type Key<'a> = Key<'a>;
    fn key(&self) -> Key<'_> {
        self.asked.set(self.asked.get() + 1);
        Key(&self.name)
    }
    fn next_key(&mut self) -> Key<'_> {
        self.name.push('+');
        Key(&self.name)
    }
}

// Both keys have one lifetime, as the bound compares a type with itself. The
// second is dropped first, while the first still has that lifetime.
fn replace<T: Item>(items: &mut Vec<T>, value: T) -> Option<T> {
    {
        let old = &items[0];
        if old.key() != value.key() {
            return None;
        }
    }
    Some(std::mem::replace(&mut items[0], value))
}

fn swap_later<T: Item>(items: &mut [T], mut value: T) -> T {
    if value.key() < items[1].key() {
        std::mem::swap(&mut items[1], &mut value);
    }
    value
}

fn advance<T: Item>(mut left: T, mut right: Box<T>) -> (T, T) {
    while left.next_key() < right.next_key() {
        std::mem::swap(&mut left, &mut *right);
    }
    (left, *right)
}

fn called<K: PartialEq, F: FnMut() -> K>(key: K, mut make: F) -> Option<F> {
    let equal = key == make();
    equal.then_some(make)
}

#[cfg(held)]
fn held<T: Item>(old: T, value: T) -> (bool, T) {
    // The second key lives to the end of the statement.
    (old.key() != value.key(), value)
}

#[cfg(kept)]
fn kept<T: Item>(old: T, mut value: T, other: T) -> bool {
    let key = old.key();
    if key != value.key() {
        value = other;
    }
    key == value.key()
}

#[cfg(both)]
fn both<T: Item>(mut item: T) -> bool {
    item.next_key() == item.next_key()
}

fn main() {
    let mut items = vec![Named::new("a"), Named::new("m")];
    let old = replace(&mut items, Named::new("a")).unwrap();
    println!("{} {}", old.asked.get(), items[0].asked.get());
    println!("{}", replace(&mut items, Named::new("b")).is_none());
    let value = swap_later(&mut items, Named::new("c"));
    println!("{} {}", value.name, items[1].name);
    let (left, right) = advance(Named::new("x"), Box::new(Named::new("xz")));
    println!("{} {}", left.name, right.name);
    let name = String::from("k");
    println!("{}", called(Key("k"), || Key(&name)).is_some());
}
