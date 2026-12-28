//! A function returns a pointer to a function, or a boxed one, as `impl
//! Fn(&u8)`. The value takes a reference of any lifetime, which its own type
//! says: `for<'r> fn(&'r u8)`. A pointer for one lifetime does not do.

fn pointer(function: fn(&u8) -> u8) -> impl Fn(&u8) -> u8 + Copy {
    function
}

fn rest() -> impl for<'r> Fn(&'r [u8]) -> &'r [u8] {
    let function: fn(&[u8]) -> &[u8] = |bytes| &bytes[1..];
    function
}

fn boxed<'a>(least: &'a u8) -> impl Fn(&u8) -> u8 + use<'a> {
    let function: Box<dyn Fn(&u8) -> u8 + 'a> = Box::new(move |number| *number.max(least));
    function
}

fn object(function: &'static dyn Fn(&u8) -> u8) -> impl FnOnce(&u8) -> u8 {
    function
}

fn optional(some: bool) -> Option<impl Fn(&u8) -> u8> {
    some.then_some((|number| number + 1) as fn(&u8) -> u8)
}

/// One of the two lifetimes is the function's own, the other its caller's.
fn chosen<'a>(other: &'a u8) -> impl Fn(&u8) -> &'a u8 {
    let function: Box<dyn for<'r> Fn(&'r u8) -> &'a u8 + 'a> = Box::new(move |_| other);
    function
}

#[cfg(fixed)]
fn fixed(function: fn(&'static u8) -> u8) -> impl Fn(&u8) -> u8 {
    function
}

#[cfg(longer)]
fn longer(function: fn(&u8) -> &'static u8) -> impl for<'r> Fn(&'r u8) -> &'r u8 {
    let same: fn(&u8) -> &u8 = function;
    let wrong: for<'r> fn(&'r u8) -> &'static u8 = same;
    wrong
}

#[cfg(narrow)]
fn narrow<'a>(function: fn(&'a u8) -> u8) -> impl for<'r> Fn(&'r u8) -> u8 + use<'a> {
    function
}

fn main() {
    let half = pointer(|number| number / 2);
    let copy = half;
    println!("{} {}", half(&8), copy(&6));
    println!("{:?}", rest()(&[1, 2, 3]));
    let least = 5;
    println!("{} {}", boxed(&least)(&4), boxed(&least)(&9));
    println!("{}", object(&|number| number * 2)(&21));
    println!(
        "{:?} {}",
        optional(true).map(|next| next(&1)),
        optional(false).is_none()
    );
    let kept = {
        let number = 7;
        chosen(&least)(&number)
    };
    println!("{kept}");
}
