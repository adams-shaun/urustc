//! What a trait declares of a generic associated type, and of the `impl
//! Trait` that its methods return, holds with the lifetimes it names. Each
//! implementation is checked, since a generic caller relies on it.

#![allow(refining_impl_trait)]

/// `Self` gives out a borrow for `'a`.
trait Get<'a> {
    fn give(self) -> &'a str;
}

impl<'a> Get<'a> for &'a str {
    fn give(self) -> &'a str {
        self
    }
}

trait Load {
    type Out;
    fn load(self) -> Self::Out;
}

impl<'a> Load for &'a str {
    type Out = &'a str;
    fn load(self) -> &'a str {
        self
    }
}

/// Longer borrows will do too.
trait AtLeast<'a> {}

impl<'a, 'b: 'a> AtLeast<'a> for &'b str {}

trait Owned {}

impl Owned for &'static str {}
impl<T: 'static> Owned for Vec<T> {}

trait Family {
    type Kept<'a>: Get<'static>;
    type Loaded<'a>: Load<Out = &'static str>;
    type Limited<'a>: Load<Out: 'static>;
    type Lent<'a>: Get<'a> + Load<Out: 'a>;
    type Pair<'a, 'b>: AtLeast<'a>
    where
        'b: 'a;
    type Many<T: 'static>: Owned;

    fn keep<'a>(text: &'a str) -> Self::Kept<'a>;
}

/// Sound only because `Kept<'a>` implements `Get<'static>` for every `'a`.
fn kept<F: Family>(text: &str) -> &'static str {
    F::keep(text).give()
}

struct Fixed;

impl Family for Fixed {
    #[cfg(not(family))]
    type Kept<'a> = &'static str;
    #[cfg(family)]
    type Kept<'a> = &'a str;

    #[cfg(not(value))]
    type Loaded<'a> = &'static str;
    #[cfg(value)]
    type Loaded<'a> = &'a str;

    #[cfg(not(constraint))]
    type Limited<'a> = &'static str;
    #[cfg(constraint)]
    type Limited<'a> = &'a str;

    type Lent<'a> = &'a str;

    type Pair<'a, 'b>
        = &'b str
    where
        'b: 'a;

    type Many<T: 'static> = Vec<T>;

    #[cfg(not(family))]
    fn keep<'a>(_: &'a str) -> &'static str {
        "fixed"
    }
    #[cfg(family)]
    fn keep<'a>(text: &'a str) -> &'a str {
        text
    }
}

trait Make {
    fn lend<'a>(&self, text: &'a str) -> impl Get<'a>;
    fn keep<'a>(&self, text: &'a str) -> impl Get<'static>;
    fn load<'a>(&self, text: &'a str) -> impl Load<Out = &'static str>;
    fn limit<'a>(&self, text: &'a str) -> impl Load<Out: 'static>;
    fn list<T: 'static>(&self, items: Vec<T>) -> impl Owned;
    fn longer<'a, 'b: 'a>(&self, short: &'a str, long: &'b str) -> impl AtLeast<'a>;
}

fn made<M: Make>(make: &M, text: &str) -> (&'static str, &'static str) {
    (make.keep(text).give(), make.load(text).load())
}

impl Make for Fixed {
    fn lend<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    #[cfg(not(method))]
    fn keep<'a>(&self, _: &'a str) -> &'static str {
        "kept"
    }
    #[cfg(method)]
    fn keep<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    #[cfg(not(output))]
    fn load<'a>(&self, _: &'a str) -> impl Load<Out = &'static str> {
        "loaded"
    }
    #[cfg(output)]
    fn load<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    #[cfg(not(limit))]
    fn limit<'a>(&self, _: &'a str) -> &'static str {
        "limited"
    }
    #[cfg(limit)]
    fn limit<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    fn list<T: 'static>(&self, items: Vec<T>) -> Vec<T> {
        items
    }

    fn longer<'a, 'b: 'a>(&self, _: &'a str, long: &'b str) -> &'b str {
        long
    }
}

#[cfg(exclusive)]
trait Unrelated {
    type Pair<'a, 'b>: AtLeast<'a>;
}

#[cfg(exclusive)]
impl Unrelated for Fixed {
    type Pair<'a, 'b> = &'b str;
}

#[cfg(parameter)]
trait Lists {
    type Many<'a, T: 'a>: Owned;
}

#[cfg(parameter)]
impl Lists for Fixed {
    type Many<'a, T: 'a> = Vec<T>;
}

/// Implementations that borrow from `Self`.
struct Lines<'a>(&'a str);

trait Walk {
    type Steps<'a>: Iterator<Item = &'a str>
    where
        Self: 'a;
    fn steps(&self) -> Self::Steps<'_>;
    fn first(&self) -> impl Iterator<Item = &str>;
}

impl<'l> Walk for Lines<'l> {
    type Steps<'a>
        = std::str::Lines<'a>
    where
        Self: 'a;
    fn steps(&self) -> std::str::Lines<'_> {
        self.0.lines()
    }
    fn first(&self) -> std::iter::Take<std::str::Lines<'_>> {
        self.0.lines().take(1)
    }
}

fn main() {
    let result = {
        let text = String::from("dropped");
        (kept::<Fixed>(&text), made(&Fixed, &text))
    };
    println!("{result:?}");

    let text = String::from("one\ntwo");
    println!("{}", Fixed.lend(&text).give());
    Fixed.limit(&text).load();
    Fixed.list(vec![1]);
    Fixed.longer(&text, "long");
    let lines = Lines(&text);
    println!("{:?}", lines.steps().collect::<Vec<_>>());
    println!("{:?}", lines.first().collect::<Vec<_>>());
}
