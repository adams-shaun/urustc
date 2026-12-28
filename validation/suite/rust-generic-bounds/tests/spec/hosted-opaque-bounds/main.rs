//! A bound of an opaque result may name an alias, a constant or a default
//! that comes later in the file, and a type that another trait gives. The
//! hidden types are the same whatever comes first.

use dep::{Pads, Row, Wraps};
use std::cell::Cell;

fn double() -> impl Fn(<Vec<u8> as IntoIterator>::Item) -> u8 {
    |item| item * 2
}

fn each<I: Iterator>(_: &I) -> impl Fn(I::Item) -> Option<I::Item> {
    |item| Some(item)
}

trait Back<'a> {
    type Out;
}

impl<'a> Back<'a> for u8 {
    type Out = &'a str;
}

fn trimmed() -> impl for<'a> Fn(<u8 as Back<'a>>::Out) -> usize {
    |text| text.trim().len()
}

fn main() {
    let row = Row(4);
    let cells = row.keeps()([Cell::new(1), Cell::new(2), Cell::new(3)]);
    cells[1].set(7);
    println!("{:?} {}", cells.map(Cell::into_inner), row.adds()(250));
    println!(
        "{:?} {:?} {:?}",
        row.pads().pad(),
        row.pads().again(),
        row.wraps().wrap()
    );
    println!(
        "{} {:?} {}",
        double()(21),
        each(&(0..3))(5),
        trimmed()("  a b ")
    );
}
