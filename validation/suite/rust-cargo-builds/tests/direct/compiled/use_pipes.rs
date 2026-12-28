//! A client that is given the crates of the two traits in another order than
//! `pipes` was, and so may number their associated types in another order.

use std::any::TypeId;

use pipe_input::Input;
use pipe_output::Output;
use pipes::{Kind, Pipe};

/// The type of this name in `pipes`.
type Reader = dyn for<'a> Pipe<'a, Read = &'a str, Sent = &'static str>;

/// Another type: what it sends borrows, and what it reads does not.
type Sender = dyn for<'a> Pipe<'a, Read = &'static str, Sent = &'a str>;

fn main() {
    let (id, any) = pipes::reader();
    println!(
        "{} {}",
        id == TypeId::of::<Reader>(),
        <Box<Reader> as Kind>::KIND
    );
    println!("{}", id == TypeId::of::<Sender>());

    // As a `Sender`, it would lend what it read for `'static`.
    let any = any.downcast::<Box<Sender>>().err().unwrap();
    let reader = any.downcast::<Box<Reader>>().unwrap();
    println!("{} {}", reader.read("read"), reader.send("text"));
}
