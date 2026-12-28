//! A closure outlives what the types of its captures do. A captured
//! `<K as Kind<'k>>::Value` does so by a bound of its own, even where `K`
//! and `'k` do not; so do a value of a type `impl Trait + 'a` and a closure
//! that another one captures.

trait Kind<'k> {
    type Value;
    fn show(value: &Self::Value) -> String;
}

struct Number;

impl<'k> Kind<'k> for Number {
    type Value = &'k u32;
    fn show(value: &&'k u32) -> String {
        format!("number {value}")
    }
}

/// `K::Value: 'a` is implied by the reference, and `'a: 'b` too.
fn borrowed<'k, 'a, 'b, K: Kind<'k>>(value: &'b &'a K::Value) -> Box<dyn Fn() -> String + 'b> {
    Box::new(move || K::show(value))
}

/// The clause gives the bound.
#[cfg(not(any(component, other)))]
fn owned<'k, 'b, K: Kind<'k>>(value: K::Value) -> Box<dyn Fn() -> String + 'b>
where
    K::Value: 'b,
{
    Box::new(move || K::show(&value))
}

/// The bound of `'k` is that of one component only.
#[cfg(component)]
fn owned<'k, 'b, K: Kind<'k>>(value: K::Value) -> Box<dyn Fn() -> String + 'b>
where
    'k: 'b,
{
    Box::new(move || K::show(&value))
}

/// A bound of the captured value says nothing of what else is captured.
#[cfg(other)]
fn owned<'k, 'b, K: Kind<'k>>(value: K::Value) -> Box<dyn Fn() -> String + 'b>
where
    K::Value: 'b,
{
    let other: Option<&'k u32> = None;
    Box::new(move || {
        assert!(other.is_none());
        K::show(&value)
    })
}

/// A closure in a closure.
#[cfg(not(nested))]
fn twice<'k, 'a, 'b, K: Kind<'k>>(value: &'b &'a K::Value) -> Box<dyn Fn() -> String + 'b> {
    let show = move || K::show(value);
    let both = move || format!("{0}, {0}", show());
    Box::new(move || both())
}

/// The inner one borrows a local.
#[cfg(nested)]
fn twice<'k, 'a, 'b, K: Kind<'k>>(value: &'b &'a K::Value) -> Box<dyn Fn() -> String + 'b> {
    let shown = K::show(value);
    let show = || &shown;
    let both = move || format!("{0}, {0}", show());
    Box::new(move || both())
}

/// The result holds no `T`, and its bound says so.
#[cfg(not(returned))]
fn counter<T: ToString>(of: T) -> impl Fn() -> usize + 'static {
    let length = of.to_string().len();
    move || length
}

#[cfg(returned)]
fn counter<T: ToString>(of: T) -> impl Fn() -> usize {
    let length = of.to_string().len();
    move || length
}

fn length_of<T: ToString>(of: T) -> Box<dyn Fn() -> usize> {
    let count = counter(of);
    Box::new(move || count() + 1)
}

fn main() {
    let seven = 7;
    println!("{}", borrowed::<Number>(&&&seven)());
    println!("{}", owned::<Number>(&seven)());
    println!("{}", twice::<Number>(&&&seven)());
    let length = {
        let text = String::from("four");
        length_of(text.as_str())
    };
    println!("{}", length());
}
