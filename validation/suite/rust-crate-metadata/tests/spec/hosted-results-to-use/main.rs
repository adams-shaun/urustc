#![deny(warnings)]
//! What must be used is a value whose own type says so, not a part of it.

use std::fmt::Debug;
use std::future::{Future, Ready, ready};

trait Service {
    type Answer;

    fn ask(&self) -> Self::Answer;
}

struct Clock(u8);

impl Service for Clock {
    type Answer = Ready<u8>;

    fn ask(&self) -> Ready<u8> {
        println!("asked {}", self.0);
        ready(self.0)
    }
}

fn service(at: u8) -> impl Service<Answer: Future<Output = u8>> {
    println!("made {at}");
    Clock(at)
}

fn list(of: u8) -> impl IntoIterator<Item = u8, IntoIter: Iterator + Debug> {
    println!("listed {of}");
    [of; 3]
}

#[cfg(any(iterator, both))]
fn lazy() -> impl Debug + Iterator<Item = u8> {
    0..3
}

fn main() {
    // The answer is a future, the service is none.
    service(1);
    list(2);
    guest::numbers();
    drop(service(3).ask());
    println!("{}", list(4).into_iter().count());
    #[cfg(iterator)]
    lazy();
    #[cfg(both)]
    (lazy(), 1);
    #[cfg(boxed)]
    (Box::new(0u8..3) as Box<dyn Iterator<Item = u8>>);
    #[cfg(of_a_library)]
    guest::steps();
}
