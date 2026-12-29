#![deny(warnings)]
#![allow(dead_code)]
//! Braces around one expression on one line are a warning where the syntax
//! needs none. A block may be there to end the life of temporaries, though.

use std::cell::RefCell;

struct Sized<const N: usize>;

impl<const N: usize> Sized<N> {
    fn get(&self) -> usize {
        N
    }
}

enum Level {
    Low = { 1 + 1 },
}

fn add(left: u32, right: u32) -> u32 {
    left + right
}

macro_rules! kind {
    ($kind:ty) => {
        add(0, 1)
    };
    ($value:expr) => {
        add(1, $value)
    };
}

macro_rules! one {
    () => {
        1
    };
}

macro_rules! add_to {
    ($block:block, $right:expr) => {
        add($block, $right)
    };
}

macro_rules! pass_on {
    (const $block:block) => {
        pass_on!(@value $block);
    };
    (@value $value:expr) => {
        const PASSED: u32 = $value;
    };
}

// The braces were asked for, though the last macro is given an expression.
pass_on!(const { 4 + 4 });
thread_local!(static KEPT: RefCell<u32> = const { RefCell::new(PASSED) });

#[rustfmt::skip]
fn main() {
    println!("{}", KEPT.with(|kept| kept.replace(1)));
    let cell = RefCell::new(3);
    // The borrow ends before the call.
    let sum = add({ *cell.borrow() }, { cell.replace(4) });
    println!("{sum} {}", cell.borrow());

    // An initializer, a scrutinee and an arm may have braces.
    let first = { sum };
    let second = match { first } {
        6 => { 1 },
        _ => 2,
    };
    if let 1 = { second } {
        println!("one");
    }

    // So may what is on lines of its own, and what is no single expression.
    let third = add(
        {
            second
        },
        { let more = 2; more },
    );
    // These constants are not only a literal.
    println!("{third} {}", Sized::<{ 1 + 2 }>.get());
    println!("{:?} {}", [0; { 1 + 1 }], Level::Low as u8);

    // Without the braces another arm would do, and `$block` has its own.
    println!("{} {}", kind!({ one!() }), add_to!({ 1 }, 2));
    // The body of a closure.
    println!("{}", (|| { third })());
    unneeded(third);
}

#[allow(unused_variables, unused_mut, unused_assignments)]
#[rustfmt::skip]
fn unneeded(value: u32) {
    let list = [1, 2, 3];
    let mut other = value;
    #[allow(unused_braces)]
    if { value == 0 } {
        other = { 1 };
    }

    #[cfg(condition)]
    if { value == 1 } {}
    #[cfg(repeated)]
    while { value == 1 } {}
    #[cfg(argument)]
    add({ value }, 1);
    #[cfg(method)]
    println!("{}", value.min({ 1 }));
    #[cfg(assigned)]
    { other = { value }; }
    #[cfg(returned)]
    fn returned() -> i32 { return { 1 }; }
    #[cfg(left_with)]
    let left = loop { break { 1 } };
    #[cfg(tail)]
    fn tail() -> i32 { { 1 } }
    #[cfg(statement)]
    { { println!() } other = 1; }
    #[cfg(index)]
    println!("{}", list[{ 1 }]);
    #[cfg(constant)]
    const ONE: i32 = { 1 };
    #[cfg(length)]
    let zeros: [u8; { 1 + 1 }] = [0; 2];
    #[cfg(count)]
    let zeros = [0; { 2 }];
    #[cfg(parameter)]
    println!("{}", Sized::<{ 1 }>.get());
    #[cfg(discriminant)]
    enum Other { One = { 1 } }
    #[cfg(passed_on)]
    macro_rules! pass { ($value:expr) => { add(1, $value) } }
    #[cfg(passed_on)]
    pass!({ 1 });
}
