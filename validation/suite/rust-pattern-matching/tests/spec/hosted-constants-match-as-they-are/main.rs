// A path to a constant in a pattern: the constant's type under the
// lifetimes of the path is a subtype of the value's, no reference is
// looked through, and a clause supplies no value but blocks only the uses
// that it answers.

use std::cell::Cell;

trait Named<'a> {
    const NAME: &'a str;
    const SEEN: Option<Cell<&'a str>>;
}

impl<'a, T> Named<'a> for T {
    const NAME: &'a str = "name";
    const SEEN: Option<Cell<&'a str>> = None;
}

struct Mark<'a>(&'a str);

trait Level {
    const LEVEL: u8;
}

impl Level for Mark<'static> {
    const LEVEL: u8 = 3;
}

impl Level for u8 {
    const LEVEL: u8 = 5;
}

impl<T> Level for Vec<T> {
    const LEVEL: u8 = 7;
}

const TOP: u8 = 9;

fn is_name<'a>(text: &'a str) -> bool {
    matches!(text, <() as Named<'a>>::NAME) && matches!(text, <() as Named<'static>>::NAME)
}

fn is_unseen<'a>(seen: Option<Cell<&'a str>>) -> bool {
    matches!(seen, <() as Named<'a>>::SEEN)
}

// The clause is for `T`; `u8` and `Vec<T>` have implementations.
fn kind<T: Level>(level: u8) -> &'static str {
    match level {
        <u8 as Level>::LEVEL => "byte",
        <Vec<T> as Level>::LEVEL => "list",
        0..=Mark::LEVEL => "low",
        _ if level == T::LEVEL => "own",
        _ => "other",
    }
}

fn is_top(level: &u8) -> bool {
    matches!(level, &TOP) && matches!(*level, TOP)
}

#[cfg(shorter)]
fn shorter<'a>(text: &'static str, _: &'a u8) -> bool {
    matches!(text, <() as Named<'a>>::NAME)
}

#[cfg(longer)]
fn longer<'a>(seen: Option<Cell<&'a str>>) -> bool {
    matches!(seen, <() as Named<'static>>::SEEN)
}

#[cfg(range_end)]
fn range_end<'a>(level: u8, _: &'a u8) -> bool {
    matches!(level, 0..=Mark::<'a>::LEVEL)
}

#[cfg(other_lifetime)]
fn other_lifetime<'a>(level: u8, _: &'a u8) -> bool {
    matches!(level, Mark::<'a>::LEVEL)
}

#[cfg(through_reference)]
fn through_reference(level: &u8) -> bool {
    matches!(level, TOP)
}

#[cfg(of_parameter)]
fn of_parameter<T: Level>(level: u8) -> bool {
    matches!(level, T::LEVEL)
}

fn main() {
    println!("{} {}", is_name("name"), is_name(Mark("mark").0));
    println!("{}", is_unseen(None));
    for level in [2, 5, 7, 8] {
        print!("{} ", kind::<u8>(level));
    }
    println!("{} {}", is_top(&9), is_top(&8));
}
