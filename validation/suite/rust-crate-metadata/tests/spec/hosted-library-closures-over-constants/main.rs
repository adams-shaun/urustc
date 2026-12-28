// Closures of a library that read a constant parameter of a function which
// the client neither names nor declares.

use middle::{added, marked};
use steps::{doubled, hidden, joined, kept, larger, next, scaled};

fn main() {
    println!("{} {}", hidden()(1), marked()("again"));
    println!(
        "{:?} {:?} {:?}",
        next(Some(1)),
        larger::<8>(Some(1)),
        added(Some(1))
    );
    println!("{:?} {:?}", joined(Some(2)), kept(Some(2)));
    println!("{:?} {:?}", scaled(Some(3)), doubled(Some(3)));
}
