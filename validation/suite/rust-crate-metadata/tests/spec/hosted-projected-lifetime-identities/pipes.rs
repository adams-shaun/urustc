//! An object type with an equality of an associated type of this crate, and
//! one of another's. A client may number the two in the other order.

use std::any::{Any, TypeId};

use inputs::Input;

pub trait Pipe<'a>: Input<'a> {
    type Sent;

    fn send(&self, to: &'a str) -> Self::Sent;
}

/// What it reads borrows from the argument, and what it sends does not.
pub type Reader = dyn for<'a> Pipe<'a, Read = &'a str, Sent = &'static str>;

pub struct Echo;

impl<'a> Input<'a> for Echo {
    type Read = &'a str;

    fn read(&self, from: &'a str) -> &'a str {
        from
    }
}

impl<'a> Pipe<'a> for Echo {
    type Sent = &'static str;

    fn send(&self, _: &'a str) -> &'static str {
        "sent"
    }
}

pub fn reader() -> (TypeId, Box<dyn Any>) {
    let reader: Box<Reader> = Box::new(Echo);
    (TypeId::of::<Reader>(), Box::new(reader))
}
