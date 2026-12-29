#![deny(warnings)]
#![allow(unexpected_cfgs, unreachable_code)]

// The caller decides what this returns, if anything does.
fn anything<T>() -> Option<T> {
    None
}

fn made<T: Default>() -> T {
    T::default()
}

fn branches(kind: u8) {
    // Nothing says what the option holds but `return`: it is `!`.
    if kind == 0 {
        return;
    } else {
        anything().unwrap_or_else(|| std::process::exit(9))
    };
}

fn arms(kind: u8) -> u8 {
    let decided = match kind {
        0 => return 7,
        1 => made(),
        _ => panic!(),
    };
    // A later use may decide it.
    let value: u8 = decided;
    value + 1
}

fn arms_undecided(kind: u8) {
    match kind {
        0 => return,
        _ => anything().unwrap_or_else(|| std::process::exit(9)),
    };
}

fn pairs(kind: u8) -> (u8, &'static str) {
    // Each element takes its type from the arms that have a value.
    match kind {
        0 => (return (0, "none"), "left"),
        1 => (1, "one"),
        2 => (2, return (2, "two")),
        _ => (kind, "many"),
    }
}

fn later(kind: u8) -> Vec<(i32,)> {
    let single = (if kind > 1 { return vec![(5,)] } else { made() },);
    let _: &(i32,) = &single;
    if kind > 0 {
        let never = (return vec![],);
        let _: (String,) = never;
    }
    vec![single]
}

#[cfg(other_value)]
fn other_value(kind: u8) {
    let pair = match kind {
        0 => (1u8, return),
        _ => ("one", 2),
    };
}

#[cfg(no_type)]
fn no_type(kind: u8) {
    if kind == 0 {
        made()
    } else {
        made()
    };
}

#[cfg(bound)]
fn bound(kind: u8) {
    // `!` has no default value.
    if kind == 0 {
        return;
    } else {
        made()
    };
}

fn main() {
    branches(0);
    arms_undecided(0);
    println!("{} {}", arms(0), arms(1));
    println!(
        "{:?} {:?} {:?} {:?}",
        pairs(0),
        pairs(1),
        pairs(2),
        pairs(3)
    );
    println!("{:?} {:?} {:?}", later(0), later(1), later(2));
}
