//! A `const` block of a function that nothing calls is evaluated as well,
//! unless its value may depend on a parameter or no path leads to it.
#![allow(dead_code, unreachable_code)]

const fn square(x: u32) -> u32 {
    x.pow(2) + x.count_ones()
}

fn unused() -> u32 {
    const { assert!(size_of::<usize>() >= 4, "too small") };
    const { square("four".len() as u32) }
}

/// No type is known here.
fn generic<T>() {
    const { panic!("{}", "of no type") }
}

trait Checked {
    fn check(&self) {
        const { panic!() }
    }
}

struct Holder<const N: usize>;

impl<const N: usize> Holder<N> {
    fn small() {
        const { assert!(N < 4) }
    }
}

async fn never_polled() {
    const { panic!() }
}

/// These conditions are known. (If anything called this function, its
/// constants would all be needed.)
fn dead_paths() -> u8 {
    if false {
        const { panic!() }
    }
    match 1 {
        0 => const { panic!() },
        _ => return 2,
    }
    const { panic!() }
}

#[cfg(FUNCTION)]
fn a() {
    const { panic!() }
}
#[cfg(CONST_FUNCTION)]
const fn b() -> u32 {
    const { square(1 << 20) }
}
struct Unit;
impl Unit {
    #[cfg(METHOD)]
    fn c(&self) {
        const { assert!(square(2) == 4) }
    }
}
#[cfg(CLOSURE)]
fn d() {
    let _never_called = || const { panic!() };
}
#[cfg(NESTED)]
fn e() {
    fn inner() {
        const { panic!() }
    }
}
#[cfg(BRANCH)]
fn f(taken: bool) {
    if taken {
        const { panic!() }
    }
}
#[cfg(ARM)]
fn g(x: u8) -> u8 {
    match x {
        0..=9 => x,
        _ => const { panic!() },
    }
}
#[cfg(ENDLESS)]
fn h() {
    loop {
        const { panic!() }
    }
}
#[cfg(LIFETIME)]
fn i<'a>(_: &'a u8) {
    const { panic!() }
}
#[cfg(SIZE)]
fn j() {
    const { assert!(size_of::<Unit>() == 1, "a unit has no size") }
}

fn main() {
    Holder::<3>::small();
    println!("{}", const { square(3) });
}
