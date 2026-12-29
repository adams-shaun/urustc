// A closure or future that holds a `T::View<'_>` is `Send` because the trait
// declares `type View<'a>: Send`, whatever the lifetimes of what it holds.

use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

trait Scoped<'a> {}

trait Source: Send {
    type View<'a>: Send + AsRef<str>
    where
        Self: 'a;
    fn view(&self) -> Self::View<'_>;
}

trait Tagged<'t> {
    type Tag: Scoped<'t> + Marked;
    type Item<'a>: for<'z> Pair<'a, 'z>;
}

trait Marked: Send {}
trait Pair<'a, 'b> {}

struct Held<T>(T);
unsafe impl<'q, T: Pair<'q, 'static>> Send for Held<T> {}

async fn pause() {}

fn sent<F: Future + Send>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

fn length<S: Source>(source: S) -> usize {
    sent(async move {
        let view = source.view();
        pause().await;
        view.as_ref().len()
    })
}

fn moved<'a, S: Source>(view: S::View<'a>) -> usize {
    fn call<F: FnOnce() -> usize + Send>(f: F) -> usize {
        f()
    }
    call(move || {
        let view = view;
        view.as_ref().len()
    })
}

// `Tag` is `Send` through `Marked`, for a `'t` that the future does not name.
fn tagged<'t, T: Tagged<'t>>(tag: T::Tag, item: T::Item<'t>) -> u8 {
    let item = Held(item);
    sent(async move {
        pause().await;
        let _both = (tag, item);
        pause().await;
        7
    })
}

#[cfg(not_declared)]
fn not_declared<'t, T: Tagged<'t>>(item: T::Item<'t>) {
    sent(async move {
        let _item = item;
        pause().await;
    })
}

#[cfg(at_one_lifetime)]
struct Lasting<T>(T);
#[cfg(at_one_lifetime)]
unsafe impl<T: Scoped<'static>> Send for Lasting<T> {}

#[cfg(at_one_lifetime)]
fn at_one_lifetime<T: Tagged<'static>>(tag: T::Tag) {
    let tag = Lasting(tag);
    sent(async move {
        let _tag = tag;
        pause().await;
    })
}

#[cfg(written_by_the_caller)]
trait Plain<'t> {
    type Out;
}

#[cfg(written_by_the_caller)]
fn written_by_the_caller<'t, T: Plain<'t>>(out: T::Out)
where
    T::Out: Send,
{
    sent(async move {
        let _out = out;
        pause().await;
    })
}

#[cfg(quantified)]
fn quantified<'t, T: Tagged<'t>>() {
    fn needs<'t, T: Tagged<'t>>()
    where
        for<'a, 'b> T::Item<'a>: Pair<'b, 'b>,
    {
    }
    needs::<T>()
}

fn any_second<'t, T: Tagged<'t>>() -> u8 {
    fn needs<'t, T: Tagged<'t>>() -> u8
    where
        for<'a, 'b> T::Item<'a>: Pair<'a, 'b>,
    {
        1
    }
    needs::<T>()
}

struct Text(String);

struct View<'a>(&'a str, Cell<u8>);

impl AsRef<str> for View<'_> {
    fn as_ref(&self) -> &str {
        self.1.set(1);
        self.0
    }
}

impl Source for Text {
    type View<'a> = View<'a>;
    fn view(&self) -> View<'_> {
        View(&self.0, Cell::new(0))
    }
}

struct Label;
struct Item<'a>(&'a u8);

impl Scoped<'_> for Label {}
impl Marked for Label {}
impl<'a> Pair<'a, '_> for Item<'a> {}

impl Tagged<'_> for Text {
    type Tag = Label;
    type Item<'a> = Item<'a>;
}

fn main() {
    let text = Text("declared".into());
    println!("{}", moved::<Text>(text.view()));
    println!("{}", length(text));
    println!(
        "{} {}",
        tagged::<Text>(Label, Item(&1)),
        any_second::<Text>()
    );
    println!("{}", Item(&3).0);
}
