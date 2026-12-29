//! `Self` names the impl's lifetimes in a pattern too. `Self(text)` matches
//! a `Label<'a>`, and what it binds has the lifetime `'a`, whatever other
//! lifetime the matched value has. So does an alias that names a lifetime.

use std::fmt::Write;

#[derive(Clone, Copy)]
struct Label<'a>(&'a str);

type Fixed = Label<'static>;

enum Shape<'a> {
    Named(&'a str),
    Sized { name: &'a str, size: u32 },
    Empty,
}

impl<'a> Label<'a> {
    /// `'b` outlives `'a`, so a `Label<'b>` is a `Label<'a>` as well.
    fn shorter<'b: 'a>(label: Label<'b>) -> &'a str {
        let Self(text) = label;
        text
    }

    /// The declaration's own name leaves the lifetime to inference.
    fn text<'b>(label: Label<'b>) -> &'b str {
        let Label(text) = label;
        text
    }

    #[cfg(longer)]
    fn longer<'b: 'a>(label: Label<'b>) -> &'b str {
        let Self(text) = label;
        text
    }

    /// A parameter's pattern is no different.
    #[cfg(parameter)]
    fn parameter<'b>(Self(_): Label<'b>) {}

    /// Neither is an assignee.
    #[cfg(assigned)]
    fn assigned<'b>(label: Label<'b>, mut text: &'b str) -> &'b str {
        Self(text) = label;
        text
    }

    fn replace<'b>(&mut self, by: &'b str) -> &'a str
    where
        'b: 'a,
    {
        let Self(text) = self;
        std::mem::replace(text, by)
    }

    /// Behind a mutable reference, the lifetimes must be equal.
    #[cfg(mutable)]
    fn mutable<'b: 'a>(label: &mut Label<'b>) {
        let Self(_text) = label;
    }
}

impl<'a> Shape<'a> {
    fn name(&self) -> &'a str {
        match *self {
            Self::Named(name) | Self::Sized { name, .. } => name,
            Self::Empty => "",
        }
    }

    /// `other` has a lifetime of its own.
    fn same(&self, other: &Shape<'_>) -> bool {
        match (self, other) {
            (Self::Sized { size, .. }, Shape::Sized { size: with, .. }) => size == with,
            (Self::Empty, Shape::Empty) => true,
            _ => self.name() == other.name(),
        }
    }

    /// A variant without fields has the type of the enum.
    #[cfg(variant)]
    fn empty(other: &Shape<'_>) -> bool {
        matches!(other, Self::Empty)
    }

    #[cfg(nested)]
    fn nested<'b>(shapes: &[Option<Shape<'b>>]) {
        let named = |shape: &Option<Shape<'b>>| matches!(shape, Some(Self::Named(_)));
        assert!(shapes.iter().any(named));
    }
}

fn fixed(label: Label<'static>) -> &'static str {
    let Fixed { 0: text } = label;
    text
}

#[cfg(aliased)]
fn aliased<'a>(label: Label<'a>) {
    let Fixed { .. } = label;
}

fn main() {
    let mut out = String::new();
    let owned = String::from("owned");
    let mut label = Label(&owned);
    {
        let short = String::from("short");
        write!(
            out,
            "{} {}",
            Label::shorter(label),
            Label::text(Label(&short))
        )
        .unwrap();
    }
    write!(out, " {} {}", label.replace("new"), label.0).unwrap();
    println!("{out} {}", fixed(Label("fixed")));
    let shapes = [
        Shape::Named(&owned),
        Shape::Sized {
            name: "square",
            size: 4,
        },
        Shape::Empty,
    ];
    for shape in &shapes {
        let same = shapes.iter().map(|other| shape.same(other));
        println!("{:?} {:?}", shape.name(), same.collect::<Vec<_>>());
    }
}
