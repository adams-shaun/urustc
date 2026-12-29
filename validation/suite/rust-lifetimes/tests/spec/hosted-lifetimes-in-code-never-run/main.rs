// Code after a statement that always leaves is no part of the program: its
// lifetimes are not checked. The types that it writes still are.

#![allow(unused_variables)]

use std::convert::Infallible;

fn keep<T: 'static>(_: T) -> u8 {
    1
}

fn returned<'a>(text: &'a str) -> &'static str {
    return "returned";
    #[allow(unreachable_code)]
    text
}

fn unfinished<'a>(text: &'a str, done: bool) -> usize {
    if done {
        return text.len();
    }
    todo!("the rest for {text}");
    #[allow(unreachable_code)]
    usize::from(keep(text))
}

fn endless<'a>(text: &'a str, mut rounds: usize) -> usize {
    loop {
        rounds += 1;
        if rounds > text.len() {
            return rounds;
        }
    }
    #[allow(unreachable_code)]
    {
        let forever: &'static str = text;
        forever.len()
    }
}

fn never() -> Infallible {
    std::panic::resume_unwind(Box::new("never"))
}

#[allow(unreachable_code)]
fn after_a_call<'a>(text: &'a str) -> u8 {
    let _value = never();
    keep(text)
}

fn all_leave<'a>(text: &'a str, at: usize) -> &'static str {
    match at {
        0 => return "zero",
        1 => panic!("one"),
        _ => return "more",
    }
    #[allow(unreachable_code)]
    text
}

#[cfg(conditional)]
fn conditional<'a>(text: &'a str, done: bool) -> &'static str {
    if done {
        return "done";
    }
    text
}

#[cfg(left_loop)]
fn left_loop<'a>(text: &'a str, done: bool) -> &'static str {
    loop {
        loop {
            if done {
                break;
            }
        }
        break;
    }
    text
}

#[cfg(other_branch)]
fn other_branch<'a>(text: &'a str, at: u8) -> &'static str {
    match at {
        0 => return "zero",
        1 => {}
        _ => loop {},
    }
    text
}

#[cfg(question_mark)]
fn question_mark<'a>(text: &'a str, at: Option<u8>) -> Option<&'static str> {
    at?;
    Some(text)
}

#[cfg(written_type)]
struct Forever<T: 'static>(T);

#[cfg(written_type)]
fn written_type<'a>(text: &'a str) {
    return;
    let _value: Forever<&'a str> = Forever(text);
}

#[cfg(written_argument)]
fn written_argument<'a>(text: &'a str) {
    return;
    keep::<&'a str>(text);
}

// The value is evaluated before the place it is assigned to.
#[cfg(assigned_value)]
fn assigned_value<'a>(text: &'a str, mut bytes: [u8; 2]) {
    bytes[{
        return;
        0
    }] = keep(text);
}

fn main() {
    let text = String::from("four");
    println!("{} {}", returned(&text), unfinished(&text, true));
    println!("{} {}", endless(&text, 0), all_leave(&text, 0));
    if text.is_empty() {
        after_a_call(&text);
    }
}
