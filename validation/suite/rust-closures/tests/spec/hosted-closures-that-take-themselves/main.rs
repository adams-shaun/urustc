//! A closure's type holds its signature, so a signature that names the type of
//! the closure has no end.

#[cfg(inside)]
struct Around<'a, F>(&'a F, u32);

#[cfg(inside)]
fn with_self<F: Fn(Around<F>) -> u32>(f: F) -> u32 {
    f(Around(&f, 4))
}

#[cfg(inside)]
fn bad() -> u32 {
    with_self(|_| 1)
}

#[cfg(reference)]
fn referred<F: Fn(&F, u32) -> u32>(f: F) -> u32 {
    f(&f, 8)
}

#[cfg(reference)]
fn bad() -> u32 {
    referred(|_, x| x)
}

#[cfg(output)]
fn next<F: Fn(Option<&F>) -> Option<F>>(f: F) -> u32 {
    f(None).map_or(0, |_| 1)
}

#[cfg(output)]
fn bad() -> u32 {
    next(|_| None)
}

/// Neither names itself, but each names the other.
#[cfg(twice)]
fn pair<F: Fn(&G) -> u32, G: Fn(&F) -> u32>(f: F, g: G) -> u32 {
    f(&g) + g(&f)
}

#[cfg(twice)]
fn bad() -> u32 {
    pair(|_| 1, |_| 2)
}

#[cfg(not(any(reference, inside, output, twice)))]
fn bad() -> u32 {
    let least = |a: u32, b: u32| if a < b { a } else { b };
    least(8, 9)
}

/// A closure that takes another one is an ordinary closure.
fn apply<F: Fn(u32) -> u32>(f: F, by: impl Fn(&F) -> u32) -> u32 {
    by(&f)
}

/// So is one that takes any function behind a trait object.
fn through<F: Fn(&dyn Fn(u32) -> u32, u32) -> u32>(f: F) -> u32 {
    f(&|x| x + 1, 8)
}

fn main() {
    println!("{}", bad());
    println!("{}", apply(|x| x + 5, |f| f(3)));
    println!("{}", through(|step, x| step(x) * 2));
}
