//! An object type whose two equalities are of traits from two crates.

use std::any::{Any, TypeId};

use pipe_input::Input;
use pipe_output::Output;

pub trait Pipe<'a>: Input<'a> + Output<'a> {}

impl<'a, T: Input<'a> + Output<'a>> Pipe<'a> for T {}

/// What it reads borrows from the argument, and what it sends does not.
pub type Reader = dyn for<'a> Pipe<'a, Read = &'a str, Sent = &'static str>;

pub trait Kind {
    const KIND: &str;
}

impl Kind for Box<Reader> {
    const KIND: &str = "reader";
}

pub struct Echo;

impl<'a> Input<'a> for Echo {
    type Read = &'a str;

    fn read(&self, from: &'a str) -> &'a str {
        from
    }
}

impl<'a> Output<'a> for Echo {
    type Sent = &'static str;

    fn send(&self, _: &'a str) -> &'static str {
        "sent"
    }
}

pub fn reader() -> (TypeId, Box<dyn Any>) {
    let reader: Box<Reader> = Box::new(Echo);
    (TypeId::of::<Reader>(), Box::new(reader))
}
