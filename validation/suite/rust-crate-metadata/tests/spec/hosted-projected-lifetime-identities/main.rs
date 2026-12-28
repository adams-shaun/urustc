//! Types that differ only in where they name their binder's lifetime, met
//! through a projection, in objects of several crates, and in large types.
#![allow(coherence_leak_check)]

use std::any::{Any, TypeId};
use std::marker::PhantomData;

use pipes::Pipe;

trait Pick<'a> {
    type Out;
}
struct Borrowed;
struct Owned;
impl<'a> Pick<'a> for Borrowed {
    type Out = &'a u8;
}
impl<'a> Pick<'a> for Owned {
    type Out = &'static u8;
}

/// Its result borrows from the argument if `T` says so.
type Picker<T> = for<'a> fn(&'a u8) -> <T as Pick<'a>>::Out;

trait Named {
    const NAME: &str;
}
impl Named for for<'a> fn(&'a u8) -> &'a u8 {
    const NAME: &str = "borrows";
}
impl Named for for<'a> fn(&'a u8) -> &'static u8 {
    const NAME: &str = "lasts";
}

fn name<T: for<'a> Pick<'a>>() -> &'static str
where
    Picker<T>: Named,
{
    <Picker<T> as Named>::NAME
}

/// Must not make a function's result last longer than its argument.
fn recast<T, U>(pick: Picker<T>) -> Option<Picker<U>>
where
    T: for<'a> Pick<'a> + 'static,
    U: for<'a> Pick<'a> + 'static,
{
    let any: Box<dyn Any> = Box::new(pick);
    any.downcast().ok().map(|pick| *pick)
}

/// The type of the same name in `pipes`, and one whose other equality
/// borrows.
type Reader = dyn for<'a> Pipe<'a, Read = &'a str, Sent = &'static str>;
type Sender = dyn for<'a> Pipe<'a, Read = &'static str, Sent = &'a str>;

/// Names the lifetime at 65,536 places before the one that matters.
type Four<T> = (T, T, T, T);
type Many<T> = Four<Four<Four<Four<T>>>>;
type Marks<'a> = PhantomData<Many<Many<&'a u8>>>;
type Borrows = for<'a> fn(Marks<'a>, &'a u8) -> &'a u8;
type Lasts = for<'a> fn(Marks<'a>, &'a u8) -> &'static u8;

fn main() {
    println!("{} {}", name::<Borrowed>(), name::<Owned>());
    println!("{}", recast::<Borrowed, Owned>(|value| value).is_none());
    println!("{}", recast::<Borrowed, Borrowed>(|value| value).is_some());

    let (id, reader) = pipes::reader();
    println!(
        "{} {}",
        pipes::Echo.send("text"),
        id == TypeId::of::<Reader>()
    );
    println!("{}", id == TypeId::of::<Sender>());
    println!("{}", reader.is::<Box<Sender>>());
    let reader = reader.downcast::<Box<Reader>>().unwrap();
    println!(
        "{} {}",
        inputs::Input::read(&**reader, "read"),
        reader.send("text")
    );

    println!("{}", TypeId::of::<Borrows>() == TypeId::of::<Lasts>());
    println!("{}", TypeId::of::<Borrows>() == TypeId::of::<Borrows>());
}
