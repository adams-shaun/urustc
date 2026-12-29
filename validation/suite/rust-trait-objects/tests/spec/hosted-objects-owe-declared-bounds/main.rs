// `dyn Reader<Item = u16>` can be written where `Reader: Source<Item = u8>`,
// but it meets neither trait: a function for all readers relies on `u8`. The
// bounds that a trait declares for its associated types are owed too, with
// their lifetimes, wherever an object stands for a type that meets the trait.

use std::marker::PhantomData;

trait Source {
    type Item;
    fn item(&self) -> Self::Item;
}

trait Reader: Source<Item = u8> {
    fn name(&self) -> String;
}

trait Parse<'a> {
    type Out: From<&'a str>;
    fn describe(&self, out: Self::Out) -> String;
}

trait NamedParse<'a>: Parse<'a> {}

struct One;

impl Source for One {
    type Item = u8;
    fn item(&self) -> u8 {
        1
    }
}

impl Reader for One {
    fn name(&self) -> String {
        "one".into()
    }
}

impl<'a> Parse<'a> for One {
    type Out = String;
    fn describe(&self, out: String) -> String {
        format!("{out}!")
    }
}

impl<'a> NamedParse<'a> for One {}

fn next<R: Reader + ?Sized>(reader: &R) -> (String, u8) {
    (reader.name(), reader.item() + 1)
}

fn parse<'a, P: NamedParse<'a> + ?Sized>(parser: &P, text: &'a str) -> String {
    parser.describe(text.into())
}

struct Held<R: Reader + ?Sized>(PhantomData<R>);

#[cfg(other_value)]
fn wrong() {
    fn item<R: Reader + ?Sized>(item: R::Item) -> u8 {
        item
    }
    item::<dyn Reader<Item = [u8; 1]>>([1]);
}

#[cfg(other_lifetime)]
fn wrong() {
    trait Texts: Source<Item = &'static str> {}
    fn item<T: Texts + ?Sized>(item: T::Item) -> &'static str {
        item
    }
    let text = String::from("gone");
    let kept = item::<dyn Texts<Item = &str>>(&text);
    drop(text);
    println!("{kept}");
}

#[cfg(any(short_text, short_text_above))]
fn wrong() {
    #[cfg(short_text)]
    fn made<'a, P: Parse<'a> + ?Sized>(text: &'a str) -> P::Out {
        text.into()
    }
    #[cfg(short_text_above)]
    fn made<'a, P: NamedParse<'a> + ?Sized>(text: &'a str) -> P::Out {
        text.into()
    }
    let text = String::from("gone");
    #[cfg(short_text)]
    let kept = made::<dyn Parse<Out = &'static str>>(&text);
    #[cfg(short_text_above)]
    let kept = made::<dyn NamedParse<Out = &'static str>>(&text);
    drop(text);
    println!("{kept}");
}

#[cfg(in_a_type)]
fn wrong() {
    let _held: Held<dyn Reader<Item = u16>> = Held(PhantomData);
}

#[cfg(copied)]
fn wrong() {
    trait Holder {
        type Value: Clone;
    }
    struct Fixed<'a>(&'a str);
    impl Clone for Fixed<'static> {
        fn clone(&self) -> Self {
            Fixed(self.0)
        }
    }
    fn copy<H: Holder + ?Sized>(value: &H::Value) -> H::Value {
        value.clone()
    }
    let text = String::from("local");
    println!("{}", copy::<dyn Holder<Value = Fixed<'_>>>(&Fixed(&text)).0);
}

fn main() {
    let reader: &dyn Reader = &One;
    println!("{:?}", next(reader));
    let parser: &dyn NamedParse<Out = String> = &One;
    println!("{}", parse(parser, &String::from("text")));
    let _held: Held<dyn Reader<Item = u8>> = Held(PhantomData);
    #[cfg(any(
        other_value,
        other_lifetime,
        short_text,
        short_text_above,
        in_a_type,
        copied
    ))]
    wrong();
}
