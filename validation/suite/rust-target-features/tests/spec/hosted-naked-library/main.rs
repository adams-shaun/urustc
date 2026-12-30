// Naked functions of another crate: one it compiled, and one whose
// instances are this crate's.
use bits::{Shape, Word, offset, offset_twice, prism};

struct Square;

impl Shape for Square {
    const SIDES: u32 = 4;

    extern "sysv64" fn area(side: u32) -> u32 {
        side * side
    }
}

struct Line;

impl Shape for Line {
    const SIDES: u32 = 1;

    extern "sysv64" fn area(_: u32) -> u32 {
        0
    }
}

fn main() {
    println!("{} {}", offset(5), offset_twice(5));
    println!("{} {}", prism::<Square>(3), prism::<Line>(3));
    let mut word = Word(8);
    println!("{} {}", word.swap(9), word.0);
    let functions = [offset, prism::<Square>, prism::<Line>];
    println!(
        "{:?}",
        functions.map(|function: extern "sysv64" fn(u32) -> u32| function(10))
    );
}
