// `|| -> PhantomData<&'b &'a ()>` proves that `'a` outlives `'b` to whoever
// holds the result. So the function item that proves `Fn() -> R` has a result
// that is well formed at the lifetimes chosen for the item. An associated type
// in its signature is asked for its clauses where it has a value; the one of a
// parameter `T` has none, and nothing is read from it.

use std::marker::PhantomData;

trait Extend<'a, 'b> {
    fn extend(self, text: &'a str) -> &'b str;
}

trait Proof<'a, 'b> {
    fn convert(self, text: &'a str) -> &'b str;
}

impl<'a, 'b, R, F> Extend<'a, 'b> for F
where
    F: Fn() -> R,
    R: Proof<'a, 'b>,
{
    fn extend(self, text: &'a str) -> &'b str {
        self().convert(text)
    }
}

impl<'a, 'b> Proof<'a, 'b> for PhantomData<&'b &'a ()> {
    fn convert(self, text: &'a str) -> &'b str {
        text
    }
}

fn proof<'b, 'a>() -> PhantomData<&'b &'a ()> {
    PhantomData
}

fn shorter<'b, 'a: 'b>(text: &'a str, _: &'b str) -> &'b str {
    let proof = proof::<'b, 'a>;
    proof.extend(text)
}

#[cfg(by_a_method)]
fn wrong<'b, 'a>(text: &'a str, _: &'b str) -> &'b str {
    let proof = proof::<'b, 'a>;
    proof.extend(text)
}

#[cfg(by_a_path)]
fn wrong<'b, 'a>(text: &'a str, _: &'b str) -> &'b str {
    Extend::<'a, 'b>::extend(proof::<'b, 'a>, text)
}

fn through<'a, 'b, T: Extend<'a, 'b>>(value: T, text: &'a str) -> &'b str {
    value.extend(text)
}

#[cfg(by_a_bound)]
fn wrong<'b, 'a>(text: &'a str, _: &'b str) -> &'b str {
    through(proof::<'b, 'a>, text)
}

// A view, of which a function item gives the one at any lifetime.
trait Lend {
    type View<'x>
    where
        Self: 'x;
    fn lend<'x>(&'x self) -> Self::View<'x>;
}

impl<T: Clone> Lend for Vec<T> {
    type View<'x>
        = &'x [T]
    where
        Self: 'x;
    fn lend<'x>(&'x self) -> &'x [T] {
        self
    }
}

fn lent<'x, T: Lend>(value: &'x T) -> T::View<'x> {
    value.lend()
}

// `T::View<'x>` has no value here, so `T: 'x` is due for no `'x`.
fn count<T: Lend>(values: &[T]) -> usize {
    let one: for<'x> fn(&'x T) -> T::View<'x> = lent;
    let first = values.first().map(one).into_iter().count();
    first + values.iter().map(lent).count() + values.iter().map(T::lend).count()
}

fn lengths(values: &[Vec<u8>]) -> usize {
    values.iter().map(lent).map(|view| view.len()).sum()
}

// Here it has one, and `T` does not outlive every `'x`.
#[cfg(unapplied)]
fn wrong<T: Clone>(values: &[Vec<T>]) -> usize {
    values.iter().map(lent).map(|view| view.len()).sum()
}

// The lifetimes that a call chooses for the item are its arguments.
trait Pair {
    type Of<'a, 'b>
    where
        'a: 'b;
}

impl Pair for u8 {
    type Of<'a, 'b>
        = &'b u8
    where
        'a: 'b;
}

fn second<'b, 'a: 'b, T: Pair>(_: &'a T, _: &'b T) -> Option<T::Of<'a, 'b>> {
    None
}

fn call<'a, 'b, R>(item: impl Fn(&'a u8, &'b u8) -> R, a: &'a u8, b: &'b u8) -> R {
    item(a, b)
}

fn chosen<'b, 'a: 'b>(a: &'a u8, b: &'b u8) -> bool {
    call(second, a, b).is_none() && call(second::<'b, 'a, u8>, a, b).is_none()
}

#[cfg(own_lifetimes)]
fn wrong<'b, 'a>(a: &'a u8, b: &'b u8) -> bool {
    call(second::<'b, 'a, u8>, a, b).is_none()
}

fn main() {
    let long = String::from("long");
    let short = String::from("short");
    println!("{}", shorter(&long, &short));
    println!("{}", through(proof::<'static, 'static>, "static"));
    println!("{}", count(&[vec![1u8], vec![2]]));
    println!("{}", lengths(&[vec![1, 2], vec![3]]));
    println!("{}", chosen(&1, &2));
}
