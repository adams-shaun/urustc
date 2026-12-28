// A clause on `<T as Lend<'x>>::Item` says nothing of `<T as Lend<'y>>::Item`,
// while a bound that the trait declares holds for every lifetime.
use std::fmt::Display;

trait Lend<'a> {
    type Item: Clone;
    fn lend(&'a self) -> Self::Item;
}

impl<'a> Lend<'a> for String {
    type Item = &'a str;
    fn lend(&'a self) -> &'a str {
        self
    }
}

trait Read<Source> {
    type Item;
    fn read(source: Source) -> Self::Item;
}

impl<'a> Read<&'a str> for u8 {
    type Item = usize;
    fn read(source: &'a str) -> usize {
        source.len()
    }
}

fn read<'x, T>(source: &'x str) -> String
where
    T: for<'a> Read<&'a str>,
    <T as Read<&'x str>>::Item: Display,
{
    show(T::read(source))
}

fn show(value: impl Display) -> String {
    format!("<{value}>")
}

fn same_lifetime<'x, T>(owner: &'x T) -> String
where
    T: Lend<'x>,
    <T as Lend<'x>>::Item: Display,
{
    show(owner.lend())
}

fn every_lifetime<T>(owner: T) -> String
where
    T: for<'a> Lend<'a>,
    for<'a> <T as Lend<'a>>::Item: Display,
{
    show(owner.lend())
}

fn declared<'x, 'y, T>(one: &'x T, two: &'y T) -> (<T as Lend<'x>>::Item, <T as Lend<'y>>::Item)
where
    T: for<'a> Lend<'a>,
{
    (one.lend().clone(), two.lend().clone())
}

#[cfg(static_clause)]
fn wrong<T>(owner: T) -> String
where
    T: for<'a> Lend<'a>,
    <T as Lend<'static>>::Item: Display,
{
    show(owner.lend())
}

#[cfg(other_lifetime)]
fn wrong<'x, 'y, T>(item: <T as Lend<'x>>::Item) -> String
where
    T: for<'a> Lend<'a>,
    <T as Lend<'y>>::Item: Display,
{
    show(item)
}

#[cfg(by_reference)]
fn wrong<'x, T>(item: <T as Read<&'x str>>::Item) -> String
where
    T: for<'a> Read<&'a str>,
    <T as Read<&'static str>>::Item: Display,
{
    show(item)
}

#[cfg(in_a_tuple)]
fn wrong<'x, T>(pair: (<T as Lend<'x>>::Item, u8)) -> (<T as Lend<'x>>::Item, u8)
where
    T: for<'a> Lend<'a>,
    (<T as Lend<'static>>::Item, u8): Copy,
{
    let copy = pair;
    drop(pair);
    copy
}

fn main() {
    let text = String::from("text");
    println!("{} {}", same_lifetime(&text), every_lifetime(text.clone()));
    println!("{}", read::<u8>(&text));
    println!("{:?}", declared(&text, &String::from("other")));
}
