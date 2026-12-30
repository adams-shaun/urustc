//! A program takes from a library the functions and statics that it needs,
//! with what those need, and each of them once.
use std::panic::catch_unwind;
use std::sync::atomic::AtomicU32;

fn main() {
    println!("{} {}", library::double(4), library::double(2));
    println!("{:?}", library::name(2));
    println!("{} {}", library::seen(), library::seen());
    let log = AtomicU32::new(0);
    println!("{}", library::checked(1, &log));
    println!("{}", catch_unwind(|| library::checked(3, &log)).is_err());
    println!("{log:?}");
}
