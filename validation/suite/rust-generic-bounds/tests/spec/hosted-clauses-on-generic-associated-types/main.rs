//! `for<'a> Self::View<'a>: Copy` on a trait is a bound of `View`, which every
//! user may assume. That needs a lifetime of its own for each of `View`'s.

use std::fmt::Debug;

trait Store
where
    for<'a> Self::View<'a>: Copy + Debug,
    for<'a, 'b> Self::View<'b>: PartialEq<&'a str>,
    for<'a> <Self::Lines<'a> as Iterator>::Item: Copy,
{
    type View<'a>
    where
        Self: 'a;
    type Lines<'a>: Iterator
    where
        Self: 'a;

    fn view(&self) -> Self::View<'_>;
    fn lines(&self) -> Self::Lines<'_>;
}

struct Text(String);

impl Store for Text {
    #[cfg(not(unmet))]
    type View<'a> = &'a str;
    #[cfg(unmet)]
    type View<'a> = String;
    type Lines<'a> = std::str::Lines<'a>;

    #[cfg(not(unmet))]
    fn view(&self) -> &str {
        &self.0
    }
    #[cfg(unmet)]
    fn view(&self) -> String {
        self.0.clone()
    }
    fn lines(&self) -> std::str::Lines<'_> {
        self.0.lines()
    }
}

fn show<S: Store>(store: &S, text: String) -> bool {
    let view = store.view();
    let (first, second) = (view, view);
    println!("{first:?}");
    second == text.as_str()
}

fn ends<S: Store>(store: &S) -> Option<[<S::Lines<'_> as Iterator>::Item; 2]> {
    store.lines().last().map(|line| [line, line])
}

/// The same lifetime for both says nothing about two different ones.
#[cfg(twice)]
trait Refused
where
    for<'a> Self::Pair<'a, 'a>: Copy,
{
    type Pair<'a, 'b>;
}

#[cfg(fixed)]
trait Refused
where
    Self::Pair<'static, 'static>: Copy,
{
    type Pair<'a, 'b>;
}

#[cfg(both)]
trait Refused
where
    for<'a> Self::Pair<'a, 'a>: Copy,
    for<'a, 'b> Self::Pair<'a, 'b>: Debug,
{
    type Pair<'a, 'b>;
}

#[cfg(any(twice, fixed, both))]
fn refused<T: Refused>() {}

fn main() {
    let text = Text("one\ntwo".to_owned());
    println!("{}", show(&text, "one".to_owned()));
    println!("{:?}", ends(&text));
}
