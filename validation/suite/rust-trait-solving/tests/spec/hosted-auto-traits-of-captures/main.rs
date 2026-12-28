//! A closure has an auto trait when every captured value does. A `Vec`, a
//! `String` or a map holds a pointer that is not null, which has what the
//! pointer has: it is `Unpin` whatever it points at.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::ptr::NonNull;

fn unpinned<R>(mut call: impl FnMut() -> R + Unpin) -> R {
    let mut pinned = Pin::new(&mut call);
    (pinned.as_mut().get_mut())()
}

fn sent<R: Send + 'static>(call: impl FnOnce() -> R + Send + 'static) -> R {
    let call: Box<dyn FnOnce() -> R + Send> = Box::new(call);
    call()
}

struct Held<T> {
    at: NonNull<T>,
}

fn main() {
    let bytes = vec![1u8, 2, 3];
    println!("{}", unpinned(move || bytes.len()));
    let text = String::from("text");
    println!("{}", unpinned(move || text.len()));
    let (map, tree) = (HashMap::from([(1, 2)]), BTreeMap::from([(1, 2)]));
    println!("{}", unpinned(move || map[&1] + tree[&1]));
    let mut queue = VecDeque::from([4, 5]);
    println!("{:?}", unpinned(move || queue.pop_front()));

    let mut value = 7;
    let held = Held {
        at: NonNull::from(&mut value),
    };
    println!("{}", unpinned(move || unsafe { *held.at.as_ptr() }));

    // What the pointer points at decides nothing here.
    let mut still = PhantomPinned;
    let held = Held {
        at: NonNull::from(&mut still),
    };
    println!(
        "{}",
        unpinned(move || size_of_val(&held.at) == size_of::<usize>())
    );

    #[cfg(pinned)]
    println!("{}", unpinned(move || std::mem::size_of_val(&still)));

    let words = vec![String::from("sent")];
    println!("{}", sent(move || words.concat()));

    // A pointer is not `Send`, not null or otherwise.
    #[cfg(shared)]
    println!("{}", sent(move || held.at.as_ptr().is_null()));
}
