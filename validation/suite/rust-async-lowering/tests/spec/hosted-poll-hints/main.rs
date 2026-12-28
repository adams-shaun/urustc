// An inlining attribute of an `async fn` is about the code in it, which runs
// when the future is polled. The function itself only makes the future.
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn polled<F: Future<Output = u32>>(future: F) -> u32 {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => 0,
    }
}

#[inline]
async fn hinted(input: u32) -> u32 {
    input + 1
}

#[inline(always)]
async fn always(input: u32) -> u32 {
    input + 2
}

#[inline(never)]
async fn never(input: u32) -> u32 {
    input + 3
}

// Neither making the future nor polling it is likely.
#[cold]
async fn cold(input: u32) -> u32 {
    input + 4
}

async fn plain(input: u32) -> u32 {
    input + 5
}

// A block has no attributes to take: those of its function are not about it.
#[inline(never)]
fn block(input: u32) -> impl Future<Output = u32> {
    async move { input + 7 }
}

#[unsafe(no_mangle)]
pub fn poll_hinted() -> u32 {
    polled(hinted(10))
}

#[unsafe(no_mangle)]
pub fn poll_always() -> u32 {
    polled(always(10))
}

#[unsafe(no_mangle)]
pub fn poll_never() -> u32 {
    polled(never(10))
}

#[unsafe(no_mangle)]
pub fn poll_cold() -> u32 {
    polled(cold(10))
}

#[unsafe(no_mangle)]
pub fn poll_plain() -> u32 {
    polled(plain(10))
}

#[unsafe(no_mangle)]
pub fn poll_block() -> u32 {
    polled(block(10))
}

#[unsafe(no_mangle)]
pub fn poll_library() -> u32 {
    polled(futures::library(10))
}

#[unsafe(no_mangle)]
pub fn poll_library_never() -> u32 {
    polled(futures::library_never(10))
}

fn main() {
    println!("{} {} {}", poll_hinted(), poll_always(), poll_never());
    println!("{} {} {}", poll_cold(), poll_plain(), poll_block());
    println!("{} {}", poll_library(), poll_library_never());
}
