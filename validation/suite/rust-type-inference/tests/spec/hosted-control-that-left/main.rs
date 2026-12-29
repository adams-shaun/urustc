//! A block without a last expression has any type once control has left it.
//! Whether it has is asked of each construct: a `break` whose value leaves
//! breaks nothing, a guard that leaves ends its arm, and a constant block is
//! a body of its own.
#![allow(unreachable_code, unused)]

/// Neither arm gets to the end of the `match`.
fn by_guard(x: u32) -> u32 {
    match x {
        _ if x > 5 => return x,
        _ if (return x + 1) => {}
        _ => return 2,
    };
}

/// `return` comes first, so the loop is never left.
fn by_break(x: u32) -> u32 {
    loop {
        if x > 5 {
            break return x * 2;
        }
        return x;
    }
}

/// Nor is a block by its label.
fn by_label(x: Option<u32>) -> u32 {
    'found: {
        if x.is_some() {
            break 'found return 1;
        }
        return 2;
    };
}

/// The first operand is evaluated in any case.
fn by_operand(x: u32) -> bool {
    (return x == 3) && x == 4;
}

/// The iterator is evaluated before the first round.
fn by_iterator(x: u32) -> u32 {
    let nothing = for i in {
        return x + 7;
        0..x
    } {
        println!("{i}");
    };
}

/// A destructuring assignment computes its value first.
fn by_assignment(x: u32) -> u32 {
    let (mut a, mut b) = (1, 2);
    (a, b) = {
        return x + a + b;
        (3, 4)
    };
}

#[cfg(constant_value)]
fn constant_value() -> u32 {
    const {
        panic!();
        1
    };
}

#[cfg(constant_never)]
fn constant_never() -> u32 {
    const { panic!() };
}

#[cfg(constant_bound)]
fn constant_bound() -> u32 {
    let x = const { panic!() };
}

// The other arm may get to the end.
#[cfg(guard_alone)]
fn guard_alone(x: u32) -> u32 {
    match x {
        1 if (return 1) => {}
        _ => {}
    };
}

#[cfg(loop_goes_on)]
fn loop_goes_on(x: u32) -> u32 {
    loop {
        if x > 5 {
            break;
        }
        break return x;
    }
}

#[cfg(condition_right)]
fn condition_right(x: bool) -> u32 {
    x && (return 1);
}

#[cfg(async_return)]
fn async_return() -> u32 {
    let later = async { return 1 };
}

fn main() {
    println!("{} {}", by_guard(6), by_guard(3));
    println!("{} {}", by_break(6), by_break(3));
    println!("{} {}", by_label(Some(1)), by_label(None));
    println!("{} {}", by_operand(3), by_operand(4));
    println!("{} {}", by_iterator(1), by_assignment(4));
}
