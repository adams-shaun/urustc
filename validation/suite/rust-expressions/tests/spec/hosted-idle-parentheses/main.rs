#![deny(warnings)]
#![allow(dead_code)]
//! Parentheses that change nothing where they stand are a warning. Others keep
//! a program's meaning, and rustc leaves some alone for the reader.

use std::fmt::Debug;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // The values of associated constants are not looked at.
    #[rustfmt::skip]
    const LAST: Point = (Point { x: 9, y: 9 });

    fn at(&self, x: i32) -> Point {
        Point { x, y: self.y }
    }
}

type Shown<'a> = &'a (dyn Debug + Send);
type Maker = Box<dyn (Fn() -> Box<dyn Debug>) + Send>;

macro_rules! twice {
    ($value:expr) => {
        ($value) * 2
    };
}

macro_rules! doubled {
    ($value:expr) => {{
        let value = ($value);
        value + value
    }};
}

macro_rules! is {
    ($value:expr, $pattern:pat) => {
        match $value {
            $pattern => true,
            _ => false,
        }
    };
}

fn show(what: impl Debug) {
    println!("{what:?}");
}

fn next(value: &mut i32) -> i32 {
    *value += 1;
    // A block at the start would be a statement.
    ({ *value } + 1)
}

// An assignment stands out as what is returned.
fn set(value: &mut i32) {
    return (*value = 5);
}

fn needed(shown: Shown<'_>, make: Maker) -> bool {
    let mut value = 1;
    show((next(&mut value), shown, make()));
    set(&mut value);
    let point = Point { x: value, y: 2 };

    // The braces would be those of the `if`.
    if (point == Point { x: 5, y: 2 }) {
        show("equal");
    }
    let Some(found) = (if value > 1 { Some(value) } else { None }) else {
        return false;
    };
    // `<` would start the arguments of the type.
    let small = found as (i64) < 9;
    let pointer = (&raw const point);
    if let true = (small && !pointer.is_null()) {
        show(Point::LAST);
    }
    let &(mut copy) = &found;
    copy += 1;
    match copy {
        near @ (5 | 6) => show(near),
        (7..=9) => show("more"),
        _ => {}
    }
    show([twice!(1 + 2), doubled!(3)]);
    is!(copy, (6 | 7))
}

fn main() {
    show(needed(&1, Box::new(|| Box::new("made"))));
    unneeded(Point { x: 1, y: 2 });
}

#[allow(unused_variables, unused_mut, unused_assignments)]
#[rustfmt::skip]
fn unneeded(point: Point) {
    let list = [1, 2, 3];
    let mut value = 0;
    // Only the lint's own level counts, that of the closest attribute.
    #[allow(unused_parens)]
    let allowed = (1);
    #[allow(unused_parens)]
    if (allowed == 1) {
        value = (2);
    }

    #[cfg(condition)]
    if (value == 1) {}
    #[cfg(scrutinee)]
    match (value) { _ => {} }
    #[cfg(taken_apart)]
    if let 1 = (value) {}
    #[cfg(iterated)]
    for at in (0..3) {}
    #[cfg(argument)]
    show((value));
    #[cfg(method)]
    show(point.at((value)));
    #[cfg(initial)]
    let other = (value);
    #[cfg(assigned)]
    { value = (1); }
    #[cfg(added)]
    { value += (1); }
    #[cfg(returned)]
    fn returned() -> i32 { return (1); }
    #[cfg(left_with)]
    let other = loop { break (1); };
    #[cfg(tail)]
    fn tail() -> i32 { (1) }
    #[cfg(arm)]
    let other = match value { _ => (1) };
    #[cfg(index)]
    show(list[(value)]);
    #[cfg(closure)]
    let add = |a: i32| (a + 1);
    #[cfg(constant)]
    const ONE: i32 = (1);
    #[cfg(pattern)]
    let (other) = value;
    #[cfg(alternative)]
    match value { (1 | 2) => {} _ => {} }
    #[cfg(parameter)]
    fn parameter((value): i32) {}
    #[cfg(length)]
    let other: [i32; (3)] = list;
    #[cfg(named_type)]
    let other: Vec<(i32)> = Vec::new();
    #[cfg(bounds)]
    let other: Box<(dyn Debug + Send)> = Box::new(1);
    #[cfg(bound)]
    let other: Box<dyn (Debug) + Send> = Box::new(1);
    #[cfg(output)]
    fn output() -> (i32) { 1 }
    #[cfg(passed_on)]
    macro_rules! pass { ($value:expr) => { show($value) } }
    #[cfg(passed_on)]
    pass!((1 + 2));
}
