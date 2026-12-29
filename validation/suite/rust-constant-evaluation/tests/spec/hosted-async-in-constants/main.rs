//! A constant may name a function that makes a future, but it may not make
//! one with a block.
#![allow(dead_code)]

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn three() -> u8 {
    3
}

/// The blocks of closures and functions run in the program.
const MAKE: fn() -> std::pin::Pin<Box<dyn Future<Output = u8>>> =
    || Box::pin(async { three().await + 1 });

const fn returns() -> u8 {
    return 5;
    #[allow(unreachable_code)]
    {
        std::mem::forget(async {});
        6
    }
}

#[cfg(CONSTANT)]
const A: () = std::mem::forget(async { 0 });
#[cfg(STATIC)]
static B: &(dyn Future<Output = ()> + Sync) = &async {};
#[cfg(FUNCTION)]
const fn make() {
    std::mem::forget(async move { 0 })
}
struct Holder;
impl Holder {
    #[cfg(MEMBER)]
    const C: () = std::mem::forget(async { 0 });
}
#[cfg(LENGTH)]
struct D(
    [u8; {
        std::mem::forget(async { 0 });
        1
    }],
);
#[cfg(DEAD)]
const E: () = {
    if false {
        std::mem::forget(async { 0 });
    }
};

fn run(future: impl Future<Output = u8>) -> u8 {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => 0,
    }
}

fn main() {
    println!("{} {}", run(MAKE()), returns());
}
