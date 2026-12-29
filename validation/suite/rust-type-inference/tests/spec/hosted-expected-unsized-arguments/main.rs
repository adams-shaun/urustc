//! The type expected of a call's result says what its arguments are, unless
//! that would put an unsized type where it cannot be.

use std::cell::RefCell;
use std::fmt::Display;

struct Tagged<T: ?Sized>(RefCell<T>);

fn first<T: Clone>(cells: &[RefCell<T>]) -> Box<T> {
    Box::new(cells[0].borrow().clone())
}

fn listed<T: Clone>(cells: &Vec<RefCell<T>>) -> Box<T> {
    first(cells)
}

fn found<T: Clone>(cell: &Option<Tagged<T>>) -> Box<T> {
    Box::new(cell.as_ref().unwrap().0.borrow().clone())
}

fn paired<T>((_, value): (u8, T)) -> Box<T> {
    Box::new(value)
}

fn leading<T>(pair: &(T, u8)) -> &T {
    &pair.0
}

fn nested<T>(((_, value), _): ((u8, T), u8)) -> Box<T> {
    Box::new(value)
}

#[cfg(tail)]
fn held<T>(cell: Box<RefCell<T>>) -> Box<T> {
    Box::new(cell.into_inner())
}

#[cfg(pointer)]
fn boxed<T>(cells: Vec<Box<T>>) -> Box<T> {
    cells.into_iter().next().unwrap()
}

#[cfg(tuple)]
fn trailing<T>(pair: &(u8, T)) -> &T {
    &pair.1
}

fn main() {
    let cells = vec![RefCell::new(5), RefCell::new(6)];
    let shown: Box<dyn Display> = listed(&cells);
    let numbers: &Vec<RefCell<i32>> = &cells;
    let found: Box<dyn Display> = found(&Some(Tagged(RefCell::new("tagged"))));
    println!("{shown} {} {found}", numbers.len());

    let pair: Box<dyn Display> = paired((1, 2.5));
    let slice: Box<[u8]> = paired((1, [2, 3]));
    let deep: Box<dyn Display> = nested(((1, 'x'), 3));
    let lead: &dyn Display = leading(&("a", 1));
    println!("{pair} {slice:?} {deep} {lead}");

    let call: Box<dyn Fn(u8) -> u8> = paired((1, |n| n + 1));
    println!("{}", call(4));

    // These types can hold a `dyn Display`, so the arguments are expected to.
    #[cfg(tail)]
    let _: Box<dyn Display> = held(Box::new(RefCell::new(1)));
    #[cfg(pointer)]
    let _: Box<dyn Display> = boxed({
        let list: Vec<Box<u8>> = vec![Box::new(1)];
        list
    });
    #[cfg(tuple)]
    let _: &dyn Display = trailing(&(1, 2));
}
