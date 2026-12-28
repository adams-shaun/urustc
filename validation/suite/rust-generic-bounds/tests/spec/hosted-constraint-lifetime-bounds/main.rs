//! `T: Load<Out: 'static>` requires that the associated type outlives a
//! lifetime, as the clause `<T as Load>::Out: 'static` does. The function
//! relies on it, so every use must meet it.

use std::any::Any;
use std::fmt::Display;

trait Load {
    type Out;
    fn load(self) -> Self::Out;
}

/// What it loads borrows a text.
struct Borrowed<'a>(&'a str);

impl<'a> Load for Borrowed<'a> {
    type Out = &'a str;
    fn load(self) -> &'a str {
        self.0
    }
}

struct Owned(u8);

impl Load for Owned {
    type Out = String;
    fn load(self) -> String {
        format!("owned {}", self.0)
    }
}

/// The box keeps the value for as long as it likes.
fn keep<T: Load<Out: Display + 'static>>(value: T) -> Box<dyn Display> {
    Box::new(value.load())
}

/// The lifetime can be a parameter.
fn within<'a, T>(value: T) -> Box<dyn Display + 'a>
where
    T: Load<Out: Display + 'a>,
{
    Box::new(value.load())
}

struct Shelf<T: Load<Out: 'static>>(Vec<T::Out>);

impl<T: Load<Out: 'static>> Shelf<T> {
    fn put(&mut self, value: T) -> &dyn Any {
        self.0.push(value.load());
        &self.0[self.0.len() - 1]
    }
}

/// A bound on this trait implies what its supertrait's constraint says.
trait Lasting: Load<Out: 'static> {
    fn boxed(self) -> Box<dyn Any>
    where
        Self: Sized,
    {
        Box::new(self.load())
    }
}

impl Lasting for Owned {}

fn lasting<T: Lasting>(value: T) -> Box<dyn Any> {
    Box::new(value.load())
}

/// One on this trait does not imply what the bounds of its item say.
trait Source {
    type Item: Load<Out: 'static>;
}

impl Source for u8 {
    type Item = Borrowed<'static>;
}

/// The constraint holds at each lifetime of the binder.
trait Read<'a> {
    type Seen;
    fn read(&self, text: &'a str) -> Self::Seen;
}

struct Length;
struct Whole;

impl<'a> Read<'a> for Length {
    type Seen = usize;
    fn read(&self, text: &'a str) -> usize {
        text.len()
    }
}

impl<'a> Read<'a> for Whole {
    type Seen = &'a str;
    fn read(&self, text: &'a str) -> &'a str {
        text
    }
}

fn seen<R: for<'a> Read<'a, Seen: Display + 'static>>(reader: R, text: &str) -> Box<dyn Display> {
    Box::new(reader.read(text))
}

#[cfg(field)]
struct Wide<'a>(Shelf<Borrowed<'a>>);

#[cfg(implementation)]
impl<'a> Lasting for Borrowed<'a> {}

#[cfg(item)]
impl<'a> Source for &'a u8 {
    type Item = Borrowed<'a>;
}

#[cfg(result)]
fn result<'a>(text: &'a str) -> impl Load<Out: 'static> + use<'a> {
    Borrowed(text)
}

trait Plain {
    fn plain<T: Load>(&self, value: T);
}

impl Plain for u8 {
    #[cfg(not(stricter))]
    fn plain<T: Load>(&self, value: T) {
        value.load();
    }
    #[cfg(stricter)]
    fn plain<T: Load<Out: 'static>>(&self, value: T) {
        value.load();
    }
}

fn main() {
    let text = String::from("text");
    println!("{} {}", keep(Owned(1)), keep(Borrowed("literal")));
    println!("{}", within(Borrowed(&text)));
    let mut shelf = Shelf(Vec::new());
    println!("{:?}", shelf.put(Borrowed("shelf")).downcast_ref::<&str>());
    println!("{:?}", lasting(Owned(2)).downcast_ref::<String>());
    println!("{:?}", Owned(3).boxed().downcast_ref::<String>());
    println!("{}", <u8 as Source>::Item::load(Borrowed("item")));
    println!("{} {}", seen(Length, &text), Whole.read(&text));
    0u8.plain(Borrowed(&text));

    #[cfg(kept)]
    let kept = {
        let text = String::from("dropped");
        keep(Borrowed(&text))
    };
    #[cfg(method)]
    let kept = Shelf(Vec::new()).put(Borrowed(&text)).is::<u8>();
    #[cfg(argument)]
    let kept = {
        fn argument(value: impl Load<Out: Display + 'static>) -> Box<dyn Display> {
            keep(value)
        }
        let text = String::from("dropped");
        argument(Borrowed(&text))
    };
    #[cfg(higher)]
    let kept = seen(Whole, &text);
    #[cfg(any(kept, method, argument, higher))]
    {
        drop(text);
        println!("{kept}");
    }
}
