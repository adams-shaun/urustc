//! A bound inside a constraint can have lifetimes of its own, also where the
//! constrained trait is stated for every lifetime already.

use std::fmt::Debug;

trait Decode<'a>: Sized {
    type Error;

    fn decode(text: &'a str) -> Result<Self, Self::Error>;
}

trait DecodeOwned: for<'a> Decode<'a> {}

impl<T: for<'a> Decode<'a>> DecodeOwned for T {}

#[derive(Debug)]
struct Code(u8);

impl PartialEq<&u8> for Code {
    fn eq(&self, other: &&u8) -> bool {
        self.0 == **other
    }
}

impl<'a> PartialEq<(&'a str, &u8)> for Code {
    fn eq(&self, other: &(&'a str, &u8)) -> bool {
        self.0 == *other.1 + other.0.len() as u8
    }
}

#[derive(Debug)]
struct Number(i64);

impl<'a> Decode<'a> for Number {
    type Error = Code;

    fn decode(text: &'a str) -> Result<Self, Code> {
        text.parse().map(Number).map_err(|_| Code(text.len() as u8))
    }
}

fn fails_with<T>(text: &str, code: u8) -> bool
where
    T: DecodeOwned<Error: for<'x> PartialEq<&'x u8>>,
{
    match T::decode(text) {
        Ok(_) => false,
        Err(error) => error == &code,
    }
}

fn fails_on<'t, T>(text: &'t str, code: u8) -> bool
where
    T: for<'a> Decode<'a, Error: for<'x> PartialEq<(&'a str, &'x u8)> + Debug>,
{
    #[cfg(shorter)]
    let owned = String::from(text);
    #[cfg(shorter)]
    let text: &'t str = &owned;
    T::decode(text).is_err_and(|error| error == (text, &code))
}

trait Table {
    type Row: for<'a> Decode<'a, Error: for<'x> PartialEq<&'x u8>>;
}

struct Numbers;

impl Table for Numbers {
    type Row = Number;
}

fn row<T: Table>(text: &str) -> bool {
    fails_with::<T::Row>(text, 3)
}

fn scan<T>(text: &str) -> usize
where
    T: for<'a> Decode<'a, Error: for<'x> Scan<'x, 'a>>,
{
    T::decode(text).map_or_else(|error| error.scan(&[1, 2], text).len(), |_| 0)
}

trait Scan<'x, 'a> {
    fn scan(&self, list: &'x [u8], text: &'a str) -> &'x [u8];
}

impl<'x, 'a> Scan<'x, 'a> for Code {
    fn scan(&self, list: &'x [u8], text: &'a str) -> &'x [u8] {
        &list[..list.len().min(text.len())]
    }
}

#[cfg(one_lifetime)]
fn narrow<T: DecodeOwned<Error: PartialEq<&'static u8>>>(text: &str) -> bool {
    fails_with::<T>(text, 1)
}

#[cfg(own_lifetime)]
struct Only;

#[cfg(own_lifetime)]
impl PartialEq<&'static u8> for Only {
    fn eq(&self, _: &&'static u8) -> bool {
        true
    }
}

#[cfg(own_lifetime)]
impl<'a> Decode<'a> for bool {
    type Error = Only;

    fn decode(_: &'a str) -> Result<bool, Only> {
        Err(Only)
    }
}

// Only a clause itself has a single place for its lifetimes.
#[cfg(clause)]
fn twice<T>()
where
    for<'a> T: for<'b> Decode<'b>,
{
}

fn main() {
    println!(
        "{} {}",
        fails_with::<Number>("many", 4),
        fails_with::<Number>("7", 1)
    );
    println!("{} {}", fails_on::<Number>("two", 0), row::<Numbers>("two"));
    println!(
        "{} {:?}",
        scan::<Number>("x"),
        Number::decode("12").map(|n| n.0)
    );
    #[cfg(own_lifetime)]
    fails_with::<bool>("", 0);
}
