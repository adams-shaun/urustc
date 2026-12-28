//! Each arm of a `match`, whatever its position, reaches the common type of
//! all arms from its own type. An arm that got there by a deref coercion
//! takes no other step when a later arm changes the lifetime.

use std::rc::Rc;

/// No type is stated for any of the results.
fn inferred(n: u32, owned: &String, shared: &Rc<str>, boxed: &Box<str>) -> usize {
    let between = match n {
        0 => "zero",
        1 => owned,
        _ => "more",
    };
    let mixed = match n {
        0 => "zero",
        1 => owned,
        2 => "two",
        3 => shared,
        4 => boxed,
        5 => "five",
        _ => owned,
    };
    let last = if n == 0 {
        "zero"
    } else if n == 1 {
        shared
    } else {
        "more"
    };
    let listed = ["zero", owned, "two", shared, boxed, "five"];
    let lengths = [between, mixed, last, listed[n as usize % 6]].map(str::len);
    lengths.iter().fold(0, |sum, len| sum * 10 + len)
}

fn stated<'a>(n: u32, owned: &'a String, shared: &'a Rc<str>) -> &'a str {
    match n {
        0 => "zero",
        1 => owned,
        2 => "two",
        3 => shared,
        _ => "more",
    }
}

/// Slices of two lengths and of a vector.
fn bytes(n: u32, list: &Vec<u8>) -> usize {
    let found = match n {
        0 => &b"ab"[..],
        1 => list,
        2 => b"xyz",
        3 => &list[1..],
        _ => b"c",
    };
    found.len()
}

/// The arms are reborrowed mutably.
fn fill(n: u32, list: &mut Vec<u8>, array: &mut [u8; 2]) {
    let chosen = match n {
        0 => &mut array[..],
        1 => list,
        _ => &mut array[1..],
    };
    chosen.fill(7);
}

fn main() {
    let owned = String::from("string");
    let shared: Rc<str> = "rc".into();
    let boxed: Box<str> = "boxed".into();
    for n in 0..7 {
        let result = inferred(n, &owned, &shared, &boxed);
        let found = bytes(n, &vec![1, 2, 3, 4]);
        println!("{result} {} {found}", stated(n, &owned, &shared));
    }
    let (mut list, mut array) = (vec![1, 2, 3], [1, 2]);
    fill(1, &mut list, &mut array);
    fill(2, &mut list, &mut array);
    println!("{list:?} {array:?}");
}
