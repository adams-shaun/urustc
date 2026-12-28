//! `!` as an operand. It converts to every type, also in a cast, and has the
//! comparison traits. Its values do not exist, so most of these functions
//! are never called: what counts is that they have types.

#![allow(unreachable_code, unused_variables)]

use std::convert::Infallible;

fn cast(never: !, choice: u8) -> u32 {
    match choice {
        0 => never as u32,
        1 => (never as f64) as u32,
        2 => (never as char) as u32,
        3 => (never as &'static str).len() as u32,
        _ => (never as String).len() as u32,
    }
}

fn compare(left: !, right: !) -> bool {
    left == right
}

fn compare_borrowed(left: &!, right: &!) -> bool {
    left < right
}

trait Named {
    fn name(&self) -> String;
}

impl Named for ! {
    fn name(&self) -> String {
        String::from("never")
    }
}

/// A reference to `!` finds the method, although nothing can call it.
fn explain(result: Result<u8, Infallible>) -> Result<u8, String> {
    result.map_err(|never| match never {})
}

fn unwrap(result: Result<u8, !>) -> u8 {
    result.unwrap_or_else(|never| never.name().len() as u8)
}

#[expect(dead_code, reason = "two variants cannot be constructed")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Shape {
    Dot(u8),
    Impossible(!),
    AlsoNot { field: ! },
}

fn area(shape: Shape) -> u8 {
    match shape {
        Shape::Dot(size) => size,
        Shape::Impossible(never) => never,
        Shape::AlsoNot { field } => field,
    }
}

fn main() {
    let functions = (
        cast as fn(!, u8) -> u32,
        compare as fn(!, !) -> bool,
        compare_borrowed as fn(&!, &!) -> bool,
    );
    println!("{}", size_of_val(&functions) / size_of::<usize>());
    println!("{:?} {}", explain(Ok(4)), unwrap(Ok(5)));
    let dot = Shape::Dot(3);
    println!(
        "{dot:?} {} {:?}",
        dot == Shape::Dot(4),
        dot.cmp(&Shape::Dot(4))
    );
    println!("{} {}", area(dot), size_of::<Shape>());
    let empty: Vec<!> = Vec::new();
    println!("{} {}", empty == Vec::<!>::new(), empty < Vec::<!>::new());
    let choice = if empty.is_empty() {
        7u32
    } else {
        unreachable!() as u32
    };
    println!("{choice}");
}
