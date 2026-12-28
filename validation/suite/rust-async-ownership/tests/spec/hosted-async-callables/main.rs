//! Functions and function pointers through the async callable traits. A
//! callable whose result is a future implements `AsyncFn` as an async
//! closure does. The crate names no other callable trait.
use std::future::{Future, Ready, ready};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    loop {
        let mut context = Context::from_waker(Waker::noop());
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

async fn plus(x: u32) -> u32 {
    x + 1
}

async fn length(text: &str) -> usize {
    text.len()
}

fn double(x: u32) -> Ready<u32> {
    ready(x * 2)
}

#[allow(improper_ctypes_definitions)]
extern "C" fn triple(x: u32) -> Ready<u32> {
    ready(x * 3)
}

fn boxed(x: u32) -> Pin<Box<dyn Future<Output = u32>>> {
    Box::pin(async move { x * 4 })
}

async fn pair<T: Clone>(x: T) -> (T, T) {
    (x.clone(), x)
}

struct Held(u32);

impl Held {
    async fn take(self) -> u32 {
        self.0
    }

    async fn read(&self) -> u32 {
        self.0
    }
}

async fn shared(f: impl AsyncFn(u32) -> u32) -> u32 {
    f(1).await + f(2).await
}

async fn exclusive(mut f: impl AsyncFnMut(u32) -> u32) -> u32 {
    f(1).await + f(2).await
}

async fn once<A, R>(f: impl AsyncFnOnce(A) -> R, a: A) -> R {
    f(a).await
}

async fn texts(f: impl AsyncFn(&str) -> usize) -> usize {
    let text = String::from("abc");
    f(&text).await + f("de").await
}

async fn all(f: impl AsyncFn(u32) -> u32 + Copy) {
    let (a, b, c) = (shared(f).await, exclusive(f).await, once(f, 5).await);
    println!("{a} {b} {c}, by reference {}", shared(&&f).await);
}

fn main() {
    block_on(async {
        all(plus).await;
        all(double).await;
        all(triple).await;
        all(boxed).await;
        all(plus as fn(u32) -> _).await;
        all(triple as extern "C" fn(u32) -> _).await;
        println!("{} {:?}", texts(length).await, once(pair, "p").await);
        let (taken, read) = (once(Held::take, Held(7)).await, Held(8));
        println!("{taken} {}", once(Held::read, &read).await);
        println!("{}", shared(async |x| x + plus(x).await).await);
    });
}
