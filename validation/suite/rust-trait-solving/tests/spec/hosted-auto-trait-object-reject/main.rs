// With this implementation `Pin::new` would pin any `Pinned` value that
// can still be moved, through its object. The code has no `unsafe`.
use std::marker::PhantomPinned;
use std::pin::Pin;

trait Pinned {
    fn pinned(self: Pin<&mut Self>) -> Pin<&mut PhantomPinned>;
}

impl Pinned for PhantomPinned {
    fn pinned(self: Pin<&mut Self>) -> Pin<&mut PhantomPinned> {
        self
    }
}

impl Unpin for dyn Pinned {}

fn main() {
    let mut value = PhantomPinned;
    let _ = Pin::new(&mut value as &mut dyn Pinned).pinned();
}
