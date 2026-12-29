//! An assignment computes its value first, which then waits in a temporary
//! while the old value is destroyed. The temporary has its own lifetimes, so
//! the loans of the old value end, however the new one is computed. Where the
//! lifetimes of both must be equal, the loans go on.
#![allow(dead_code, unused_assignments, unused_mut)]

use std::cell::Cell;

struct Guard<'a>(&'a mut u32);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
        println!("drop {}", self.0);
    }
}

/// `'a` is invariant.
struct Slot<'a>(&'a mut u32, Cell<Option<&'a u32>>);

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
    }
}

trait Source {
    type Item<'a>
    where
        Self: 'a;

    fn next<'a>(&'a mut self) -> Self::Item<'a>;

    fn restart(&mut self);
}

#[cfg(projected)]
fn projected<S: Source>(source: &mut S) {
    let mut item = None;
    item = Some(source.next());
    item = None;
    source.restart();
}

fn main() {
    let (mut one, mut two, mut three) = (10, 20, 30);

    let mut guard = Some(Guard(&mut one));
    guard = Some(Guard(&mut two));
    one += 100;
    guard = if one > 100 {
        Some(Guard(&mut three))
    } else {
        None
    };
    two += 100;
    guard = match two {
        0 => return,
        _ => None,
    };
    three += 100;
    println!("{one} {two} {three} {}", guard.is_none());

    let mut print: Box<dyn Fn() + '_> = Box::new(|| println!("{one}"));
    print();
    print = loop {
        break Box::new(|| println!("{two}"));
    };
    one += 100;
    print();

    let mut pair = (Some(Guard(&mut one)), 1);
    pair = (None, 2);
    one += 100;
    println!("{one} {}", pair.1);

    let mut slot = Some(Slot(&mut one, Cell::new(None)));
    println!("{}", slot.is_some());
    #[cfg(invariant)]
    {
        slot = None;
        one += 100;
    }
    #[cfg(constant)]
    {
        slot = const { None };
        one += 100;
    }
}
