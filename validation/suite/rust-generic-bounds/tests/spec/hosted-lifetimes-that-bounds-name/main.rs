//! Before edition 2024 an opaque result captures the lifetimes that its
//! bounds name, also one that the type of the bound does not keep: `Step<'a>`
//! is `usize`. An elided lifetime in the bounds of an associated type is the
//! signature's.

/// An index into `'text`.
type Step<'text> = usize;

fn letters<'text>(text: &'text str) -> impl Fn(Step<'text>) -> char {
    move |at| text.as_bytes()[at] as char
}

/// Only the lifetime of `text` is named.
fn matches<'text, 'word>(text: &'text str, word: &'word str) -> impl Iterator<Item = Step<'text>> {
    let first = word.as_bytes()[0];
    text.bytes()
        .enumerate()
        .filter(move |&(_, b)| b == first)
        .map(|(at, _)| at)
}

/// The elided lifetime is that of `line`.
fn longer(line: &str) -> impl Iterator<Item: PartialEq<&str>> {
    line.split(' ').filter(|part| part.len() > 2)
}

#[cfg(unnamed)]
fn hidden<'text>(text: &'text str) -> impl Fn(usize) -> char {
    move |at| text.as_bytes()[at] as char
}

fn main() {
    let text = String::from("a borrow of a word");
    let letter = letters(&text);
    println!("{} {}", letter(2), letter(3));

    let found = {
        let word = String::from("owed");
        matches(&text, &word)
    };
    println!("{:?}", found.collect::<Vec<_>>());

    println!("{}", longer(&text).count());

    #[cfg(borrowed)]
    let late = {
        let short = String::from("short");
        letters(&short)
    };
    #[cfg(borrowed)]
    println!("{}", late(0));
    #[cfg(unnamed)]
    println!("{}", hidden(&text)(0));
}
