//! An auto trait of a future holds for every lifetime that the held values
//! can have: `unsafe impl Send for Pinned<'static>` says nothing of a value
//! that borrows from the future itself.
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Only one that borrows for `'static` may change threads.
struct Pinned<'a> {
    text: &'a str,
    seen: *const u8,
}
unsafe impl Send for Pinned<'static> {}

/// `T: 'a` holds for the types that a `Slot<'a, T>` can be made of, which a
/// future does not know of the ones it holds.
struct Slot<'a, T> {
    value: T,
    seen: *const &'a u8,
}
unsafe impl<'a, T: Send + 'a> Send for Slot<'a, T> {}

fn pinned(text: &str) -> Pinned<'_> {
    Pinned {
        text,
        seen: text.as_ptr(),
    }
}

fn slot<'a, T: 'a>(value: T) -> Slot<'a, T> {
    Slot {
        value,
        seen: std::ptr::null(),
    }
}

async fn pause() {}

/// It has `pinned` before it starts, and at no suspension.
async fn shown(pinned: Pinned<'_>) -> usize {
    let length = pinned.text.len() + usize::from(pinned.seen.is_null());
    pause().await;
    length
}

fn sent<F: Future + Send>(future: F) -> F {
    future
}

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn local(text: String) -> impl Future<Output = usize> + Send {
    sent(async move {
        let length = {
            let pinned = pinned(&text);
            pinned.text.len()
        };
        #[cfg(borrowed)]
        let kept = pinned(&text);
        pause().await;
        #[cfg(borrowed)]
        drop(kept);
        length
    })
}

fn slots<T: Send + Clone>(value: T) -> impl Future<Output = bool> + Send {
    sent(async move {
        #[cfg(not(at_most_one))]
        let held = slot(3u8);
        #[cfg(at_most_one)]
        let held = slot(value.clone());
        pause().await;
        drop((value, held.value));
        held.seen.is_null()
    })
}

fn main() {
    println!("{}", run(local(String::from("held"))));
    println!("{}", run(slots("cloned")));
    println!("{}", run(sent(shown(pinned("forever")))));
    #[cfg(borrowed_block)]
    {
        let text = String::from("short");
        run(sent(async { shown(pinned(&text)).await }));
    }
    #[cfg(awaited)]
    run(sent(async {
        let text = String::from("short");
        shown(pinned(&text)).await
    }));
    #[cfg(parameter)]
    {
        let text = String::from("short");
        run(sent(shown(pinned(&text))));
    }
}
