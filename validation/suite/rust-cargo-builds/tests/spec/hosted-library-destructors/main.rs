use doors::{Guard, INSIDE, LEFT, enter};
use std::sync::atomic::Ordering;

/// This guard is not loud, so its end is a subtraction and a store.
#[unsafe(no_mangle)]
pub fn visit() -> u32 {
    let _guard = enter(7, false);
    INSIDE.load(Ordering::Relaxed)
}

struct Party {
    host: Guard,
    guests: Vec<Guard>,
}

fn main() {
    println!("{} {}", visit(), LEFT.load(Ordering::Relaxed));
    let party = Party {
        host: enter(1, true),
        guests: vec![enter(2, true), enter(3, false)],
    };
    println!("{}", visit());
    let host = party.host;
    drop(party.guests);
    println!("{}", LEFT.load(Ordering::Relaxed));
    // Behind a pointer, the same destructor is reached through a table.
    let shown: Box<dyn std::any::Any> = Box::new(host);
    println!("{}", INSIDE.load(Ordering::Relaxed));
    drop(shown);
    println!("{}", INSIDE.load(Ordering::Relaxed));
}
