// `impl<T> Kept for &'static T` meets `trait Kept: 'static` because its
// header implies `T: 'static`. A use of that implementation has to prove it:
// `keep` relies on `&'static T: Kept` for `T: 'static`, though none of its
// clauses says so.

use std::fmt::Display;

trait Kept: 'static {}
impl<T> Kept for &'static T {}

trait KeptToo: Kept {}
impl<T> KeptToo for &'static T {}

fn keep<T: Display>(value: T) -> Box<dyn Display>
where
    &'static T: Kept,
{
    Box::new(value)
}

fn keep_too<T: Display>(value: T) -> Box<dyn Display>
where
    &'static T: KeptToo,
{
    Box::new(value)
}

struct Slot<T>(T);

impl<T: Display> Slot<T>
where
    &'static T: Kept,
{
    fn boxed(self) -> Box<dyn Display> {
        Box::new(self.0)
    }
}

#[cfg(inferred)]
fn wrong() -> Box<dyn Display> {
    keep(&String::from("text"))
}

#[cfg(generic)]
fn wrong<T: Display>(value: T) {
    keep::<T>(value);
}

#[cfg(by_supertrait)]
fn wrong(text: &str) -> Box<dyn Display> {
    keep_too(text)
}

#[cfg(method)]
fn wrong(text: &str) -> Box<dyn Display> {
    Slot(text).boxed()
}

fn long<T: Display + 'static>(value: T) -> Box<dyn Display> {
    keep(value)
}

fn given<T: Display>(value: T) -> Box<dyn Display>
where
    &'static T: Kept,
{
    keep(value)
}

fn main() {
    println!("{} {}", long("long"), given(String::from("given")));
    println!("{}", keep_too(2));
    println!("{}", Slot('c').boxed());
}
