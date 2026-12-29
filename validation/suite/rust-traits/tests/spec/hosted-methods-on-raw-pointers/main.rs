//! With `arbitrary_self_types_pointers`, the search for a method follows raw
//! pointers after every reference: a method may take `self: *const Self`.

#![feature(arbitrary_self_types_pointers)]

use std::ops::Deref;

struct Cell(u8);

impl Cell {
    fn value(self: *const Self) -> u8 {
        unsafe { (*self).0 }
    }

    fn set(self: *mut Self, value: u8) {
        unsafe { (*self).0 = value }
    }

    #[allow(dead_code)]
    fn borrowed(&self) -> u8 {
        self.0
    }
}

trait Node {
    fn weight(self: *const Self) -> u8;
    fn grow(self: *mut Self, by: u8);

    fn twice(self: *const Self) -> u8 {
        self.weight() * 2
    }
}

impl Node for Cell {
    fn weight(self: *const Self) -> u8 {
        self.value()
    }

    fn grow(self: *mut Self, by: u8) {
        self.set(self.value() + by)
    }
}

/// Its referent is a pointer, whose pointee the search reaches too.
struct Handle(*mut Cell);

impl Deref for Handle {
    type Target = *mut Cell;

    fn deref(&self) -> &*mut Cell {
        &self.0
    }
}

fn grown<T: Node + ?Sized>(node: *mut T) -> u8 {
    node.grow(1);
    node.twice()
}

#[cfg(strengthen)]
fn refused(cell: *const Cell) {
    cell.set(1);
}

#[cfg(reference)]
fn refused(cell: *const Cell) -> u8 {
    cell.borrowed()
}

#[cfg(unknown)]
fn refused(node: *const dyn Node) -> u8 {
    node.value()
}

fn main() {
    let mut cell = Cell(4);
    let cell: *mut Cell = &mut cell;
    println!("{}", cell.value());
    cell.set(6);
    println!("{} {}", cell.value(), (&cell).value());

    let node: *mut dyn Node = cell;
    node.grow(2);
    println!("{} {}", node.weight(), node.twice());

    println!("{} {}", Handle(cell).value(), Box::new(cell).twice());
    println!("{} {}", grown(cell), grown(node));
}
