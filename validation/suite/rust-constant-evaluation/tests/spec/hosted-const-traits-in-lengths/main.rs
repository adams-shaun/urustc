//! The length in a declaration may call a method of a `const` trait, whose
//! signature and impls it needs before their turn.
#![feature(const_trait_impl, const_ops, const_cmp, const_destruct)]
use std::ops::Add;

struct Record {
    name: [u8; 7u8.size()],
    rows: [u8; Row([0u16; 3]).twice()],
    sum: [u8; (Meters(1) + Meters(2)).0],
    checked: [u8; if Meters(2) == Meters(3) { 1 } else { 5 }],
    counted: [u8; counted()],
}

const trait Size {
    fn size(&self) -> usize;
    fn twice(&self) -> usize {
        self.size() * 2
    }
}

const impl Size for u8 {
    fn size(&self) -> usize {
        *self as usize
    }
}

struct Row<T>(T);

const impl<T, const N: usize> Size for Row<[T; N]> {
    fn size(&self) -> usize {
        size_of::<T>() * N
    }
}

#[derive(Clone, Copy)]
struct Meters(usize);

const impl Add for Meters {
    type Output = Meters;
    fn add(self, other: Meters) -> Meters {
        Meters(self.0 * 10 + other.0)
    }
}

const impl PartialEq for Meters {
    fn eq(&self, other: &Meters) -> bool {
        self.0 == other.0
    }
}

/// Adds to its counter when a scope ends.
struct Guard<'a>(&'a mut usize, usize);

const impl Drop for Guard<'_> {
    fn drop(&mut self) {
        *self.0 = *self.0 * 10 + self.1;
    }
}

const fn counted() -> usize {
    let mut count = 0;
    {
        let _first = Guard(&mut count, 2);
    }
    let _ = Guard(&mut count, 1);
    count
}

static LETTERS: [char; 'c'.size()] = ['x'; 3];

const impl Size for char {
    fn size(&self) -> usize {
        *self as usize - 96
    }
}

trait Named {
    fn name(&self) -> String;
}

impl Named for [u8; 4u8.size()] {
    fn name(&self) -> String {
        format!("four of {}", self[0])
    }
}

#[cfg(RUNTIME)]
impl Size for i8 {
    fn size(&self) -> usize {
        3
    }
}
#[cfg(RUNTIME)]
struct Wrong([u8; 1i8.size()]);

#[cfg(CYCLE)]
const trait Wrong {
    fn wrong(&self, of: [u8; 1u8.wrong([0; 1])]) -> usize;
}
#[cfg(CYCLE)]
const impl Wrong for u8 {
    fn wrong(&self, of: [u8; 1]) -> usize {
        1
    }
}

#[cfg(UNKNOWN)]
struct Wrong([u8; 1i16.size()]);

fn main() {
    let r = Record {
        name: [1; 7],
        rows: [2; 12],
        sum: [3; 12],
        checked: [4; 5],
        counted: [5; 21],
    };
    println!("{} {} {}", r.name.len(), r.rows.len(), r.sum.len());
    println!("{} {} {}", r.checked.len(), r.counted.len(), LETTERS.len());
    println!("{}", [9u8; 4].name());
}
