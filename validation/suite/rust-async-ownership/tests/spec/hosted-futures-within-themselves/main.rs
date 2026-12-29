// A future holds the futures it awaits. One that would hold its own kind has
// no size, unless a pointer is between them, whether or not the program
// calls the function.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

fn finish<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

async fn passed<F: Future>(future: F) -> F::Output {
    future.await
}

// A box stands between a call and the next.
async fn sum(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        n + Box::pin(sum(n - 1)).await
    }
}

async fn sum_passed(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        n + passed(Box::pin(sum_passed(n - 1))).await
    }
}

fn sum_object(n: u32) -> Pin<Box<dyn Future<Output = u32>>> {
    Box::pin(async move {
        if n == 0 {
            0
        } else {
            n + sum_object(n - 1).await
        }
    })
}

// The futures wait in a vector.
async fn tree(depth: u32) -> u32 {
    let below: Vec<_> = (0..depth).map(tree).collect();
    let mut leaves = u32::from(depth == 0);
    for one in below {
        leaves += Box::pin(one).await;
    }
    leaves
}

// Dropped before the body waits, so its frame never holds it.
async fn discarded(n: u32) -> u32 {
    drop(discarded(n + 1));
    passed(async { n }).await
}

trait Depth {
    async fn depth(&self) -> u32;
}

struct Leaf;
struct Node<A>(A);

impl Depth for Leaf {
    async fn depth(&self) -> u32 {
        0
    }
}

// The future of `Node<A>` holds that of `A`, another type.
impl<A: Depth> Depth for Node<A> {
    async fn depth(&self) -> u32 {
        1 + self.0.depth().await
    }
}

#[cfg(own_call)]
async fn own_call(n: u32) {
    if n > 0 {
        own_call(n - 1).await
    }
}

#[cfg(both)]
mod both {
    pub async fn even(n: u32) -> bool {
        n == 0 || odd(n - 1).await
    }

    pub async fn odd(n: u32) -> bool {
        n != 0 && even(n - 1).await
    }
}

#[cfg(method)]
impl Depth for u32 {
    async fn depth(&self) -> u32 {
        if *self == 0 {
            0
        } else {
            1 + (*self - 1).depth().await
        }
    }
}

#[cfg(through_other)]
async fn through_other(n: u32) {
    if n > 0 {
        passed(through_other(n - 1)).await
    }
}

#[cfg(through_block)]
fn through_block(n: u32) -> impl Future<Output = ()> {
    async move {
        if n > 0 {
            through_block(n - 1).await
        }
    }
}

#[cfg(of_blanket)]
mod of_blanket {
    pub trait Count {
        async fn count(&self, n: u32) -> u32;
    }

    impl<T: Copy> Count for T {
        async fn count(&self, n: u32) -> u32 {
            if n == 0 { 0 } else { self.count(n - 1).await }
        }
    }
}

#[cfg(held_unused)]
async fn held_unused(n: u32) {
    let next = Some(held_unused(n + 1));
    passed(async {}).await;
    drop(next);
}

#[cfg(growing)]
async fn growing<T>(n: u32) {
    if n > 0 {
        growing::<(T, T)>(n - 1).await
    }
}

fn main() {
    println!("{} {}", finish(sum(4)), finish(sum_passed(5)));
    println!("{} {}", finish(sum_object(6)), finish(tree(4)));
    println!(
        "{} {}",
        finish(discarded(7)),
        finish(Node(Node(Leaf)).depth())
    );
}
