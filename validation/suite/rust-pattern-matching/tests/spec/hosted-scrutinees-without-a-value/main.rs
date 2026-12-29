// A `match` on an expression that never has a value takes its type from the
// patterns, and so does such an element of a tuple.

#![allow(unreachable_code, unused_variables)]

fn stop(code: u8) -> ! {
    std::process::exit(i32::from(code))
}

fn named(level: u8) -> &'static str {
    match level {
        0 => "none",
        1 => "some",
        _ => match stop(level) {
            true => "yes",
            false => "no",
        },
    }
}

fn first_word(text: &str) -> usize {
    match {
        return text.find(' ').unwrap_or(text.len());
    } {
        Some((length, "word")) if length > 3 => length,
        Some((length, _)) => length,
        None => 0,
    }
}

fn pair(known: bool) -> (u8, &'static str) {
    if known {
        return (1, "known");
    }
    let pair = (stop(3), "unknown");
    match pair {
        (0, name) => (0, name),
        (level @ 1..=9, name) => (level, name),
        (_, name) => (9, name),
    }
}

fn nothing(code: Option<u8>) -> u8 {
    match code {
        Some(code) => match stop(code) {},
        None => 4,
    }
}

#[cfg(borrowed)]
fn borrowed() -> u8 {
    match stop(1) {
        ref text if *text == "a" => 1,
        _ => 2,
    }
}

#[cfg(missing)]
fn missing() -> u8 {
    match stop(1) {
        true => 1,
    }
}

#[cfg(two_types)]
fn two_types() -> u8 {
    match stop(1) {
        1 => 1,
        "a" => 2,
        _ => 3,
    }
}

#[cfg(no_arms_place)]
fn no_arms_place(value: &bool) -> u8 {
    match *value {}
}

fn main() {
    println!("{} {}", named(0), named(1));
    println!(
        "{} {:?} {}",
        first_word("two words"),
        pair(true),
        nothing(None)
    );
}
