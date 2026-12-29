// Destroying a `Cow` of a type that holds another `Cow` destroys their owned
// forms. What those need live is all that has to live.

use std::borrow::Cow;

#[derive(Clone)]
struct Name<'a> {
    text: Cow<'a, str>,
}

struct Label<'a> {
    name: Cow<'a, Name<'a>>,
    all: Cow<'a, [Name<'a>]>,
}

fn later() -> usize {
    let label;
    let text = String::from("later");
    let name = Name {
        text: Cow::Borrowed(&text),
    };
    label = Label {
        name: Cow::Borrowed(&name),
        all: Cow::Borrowed(std::slice::from_ref(&name)),
    };
    label.name.text.len() + label.all.len()
}

fn collected() -> Vec<usize> {
    let mut labels = Vec::new();
    let names = ["one", "three"].map(|text| Name {
        text: Cow::Borrowed(text),
    });
    for name in &names {
        labels.push(Label {
            name: Cow::Borrowed(name),
            all: Cow::Owned(vec![name.clone(); 2]),
        });
    }
    labels
        .iter()
        .map(|l| l.name.text.len() * l.all.len())
        .collect()
}

fn of_parameter<T: Clone>(value: T) -> T {
    let outer: Cow<Cow<T>>;
    let inner = Cow::Borrowed(&value);
    outer = Cow::Borrowed(&inner);
    T::clone(&**outer)
}

#[cfg(any(owned, borrowed))]
struct Noted<'a>(&'a str);

#[cfg(any(owned, borrowed))]
impl Drop for Noted<'_> {
    fn drop(&mut self) {
        println!("{}", self.0);
    }
}

#[cfg(any(owned, borrowed))]
impl Clone for Noted<'_> {
    fn clone(&self) -> Self {
        Noted(self.0)
    }
}

#[cfg(owned)]
fn owned() {
    let outer: Cow<Cow<Noted>>;
    let text = String::from("gone");
    let inner: Cow<Noted> = Cow::Owned(Noted(&text));
    outer = Cow::Owned(inner);
}

#[cfg(borrowed)]
fn borrowed() {
    let outer: Cow<Cow<Noted>>;
    let text = String::from("gone");
    let inner: Cow<Noted> = Cow::Owned(Noted(&text));
    outer = Cow::Borrowed(&inner);
}

fn main() {
    println!("{} {:?} {}", later(), collected(), of_parameter(7));
}
