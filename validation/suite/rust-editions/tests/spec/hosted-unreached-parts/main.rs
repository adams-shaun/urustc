#![deny(unreachable_code)]
#![allow(unused_variables, unused_mut, unused_assignments)]
//! Control leaves in the middle of an expression too. The first part that it
//! does not reach is reported, and nothing more after that.

macro_rules! steps {
    ($first:expr, $last:expr) => {
        $first;
        $last
    };
}

struct Pair {
    left: u32,
    right: u32,
}

impl Pair {
    fn sum(&self, more: u32) -> u32 {
        self.left + self.right + more
    }
}

fn add(left: u32, right: u32) -> u32 {
    left + right
}

fn apply(left: u32, change: impl Fn(u32) -> u32) -> u32 {
    change(left)
}

// An operand that leaves is reached itself, and so is the end of a loop
// that `break` leaves, of a cast, and of a constant.
fn reached(x: Option<u32>) -> u32 {
    let Some(y) = x else { return 0 };
    let z = loop {
        if y > 3 {
            break y;
        }
        return match y {
            0 => return 1,
            1 => add(1, y),
            _ => y,
        };
    };
    let all = if z > 5 { return z } else { z + 1 };
    let first = all == 1 || return add(z, all);
    let never = || -> u32 { panic!() };
    while all > 5 {
        return never();
    }
    add(all, first as u32)
}

#[cfg(argument)]
fn argument() -> u32 {
    add(return 1, 2)
}

#[cfg(call)]
fn call() -> u32 {
    add(1, return 2)
}

#[cfg(method)]
fn method(pair: &Pair) -> u32 {
    pair.sum(return 2)
}

#[cfg(closure)]
fn closure() -> u32 {
    apply(return 1, |x| x)
}

#[cfg(operator)]
fn operator(x: u32) -> u32 {
    !{ return 1 } + x
}

#[cfg(literal)]
fn literal() -> u32 {
    let pair = Pair {
        left: return 1,
        right: 2,
    };
}

#[cfg(operand)]
fn operand(x: bool) -> bool {
    (return true) && x
}

#[cfg(converted)]
fn converted() -> u64 {
    let x = (return 1) as u32;
    2
}

#[cfg(condition)]
fn condition() {
    if (return) {
        println!("no");
    }
}

#[cfg(repeated)]
fn repeated() {
    while (return) {
        println!("no");
    }
}

#[cfg(scrutinee)]
fn scrutinee() {
    match (return) {
        () => println!("no"),
    }
}

#[cfg(guarded)]
fn guarded(x: u32) -> u32 {
    match x {
        1 if (return 1) => 2,
        _ => 3,
    }
}

#[cfg(iterated)]
fn iterated() {
    for x in Some::<u32>(return) {
        println!("no");
    }
}

#[cfg(propagated)]
fn propagated(x: Result<!, u32>) -> Result<u32, u32> {
    x?;
    Ok(1)
}

#[cfg(assigned)]
fn assigned() {
    let (mut a, mut b) = (1, 2);
    (a, b) = return;
}

#[cfg(last_of_macro)]
fn last_of_macro() {
    steps!(return, println!("no"));
}

// `never` is not reached, but what is left there starts anew.
#[cfg(twice)]
#[allow(unreachable_code)]
fn twice() -> u32 {
    return 1;
    #[deny(unreachable_code)]
    add(1, return 2)
}

#[cfg(otherwise)]
fn otherwise(x: Option<u32>) {
    let Some(y) = (return) else {
        println!("no");
        return;
    };
}

#[cfg(after_label)]
fn after_label() {
    'all: {
        loop {
            continue;
        }
        break 'all;
    }
}

fn main() {
    println!(
        "{} {} {}",
        reached(None),
        reached(Some(0)),
        reached(Some(2))
    );
    println!(
        "{} {} {}",
        reached(Some(4)),
        reached(Some(9)),
        reached(Some(1))
    );
    println!("{}", Pair { left: 1, right: 2 }.sum(apply(3, |x| x + 1)));
    steps!(println!("one"), println!("two"));
}
