// The future of an async closure's call borrows the closure, unless all it
// uses lies behind shared references: these are copied, and the future outlives
// the closure.

use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

type Task<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

struct Names<'a> {
    first: &'a String,
    rest: &'a [String],
}

fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => unreachable!(),
    }
}

fn length<'a>(text: &'a str) -> impl Future<Output = usize> + 'a {
    let length = async || text.len();
    length()
}

fn tails<'a>(text: &'a str) -> Vec<Task<'a, &'a str>> {
    let tail = async move |from: usize| &text[from..];
    (0..3)
        .map(|from| Box::pin(tail(from)) as Task<'a, &'a str>)
        .collect()
}

fn fields<'a>(names: Names<'a>) -> Task<'a, String> {
    let join = async move || format!("{} and {}", *names.first, names.rest.len());
    Box::pin(join())
}

#[cfg(owned)]
fn owned<'a>(text: String) -> impl Future<Output = usize> {
    let length = async move || text.len();
    length()
}

#[cfg(by_value)]
fn by_value<'a>(text: &'a str) -> impl Future<Output = &'a str> + 'a {
    let same = async move || text;
    same()
}

#[cfg(reborrowed)]
fn reborrowed<'a>(count: &'a mut u32) -> impl Future<Output = ()> + 'a {
    let mut add = async move || *count += 1;
    add()
}

fn main() {
    println!("{}", run(length("four")));
    for task in tails("abc") {
        println!("{}", run(task));
    }
    let rest = [String::from("b"), String::from("c")];
    println!(
        "{}",
        run(fields(Names {
            first: &String::from("a"),
            rest: &rest
        }))
    );
    #[cfg(owned)]
    run(owned(String::new()));
    #[cfg(by_value)]
    run(by_value(""));
    #[cfg(reborrowed)]
    run(reborrowed(&mut 1));
}
