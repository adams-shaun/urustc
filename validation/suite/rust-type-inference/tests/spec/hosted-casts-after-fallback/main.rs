//! A cast is checked once every literal and every `!` has its type. It does
//! not tell a closure what to return, as a coercion does.

use std::rc::Rc;

type Count = Box<dyn Fn() -> u8>;

fn main() {
    // The coercion decides the literal, and what a body that never ends
    // stands for.
    let three: Count = Box::new(|| 3);
    let unit: Box<dyn Fn()> = Box::new(|| panic!("never called"));

    // Another use decides them before the cast is checked.
    let four = || 4;
    let object = &four as &dyn Fn() -> u8;
    let sum: u8 = four() + object();

    // The literal is an `i32` here, and the body's result `!`.
    let five = Box::new(|| 5) as Box<dyn Fn() -> i32>;
    let ends = Rc::new(|| std::process::exit(0)) as Rc<dyn Fn() -> !>;
    // Types that no default fits stay open until the cast.
    let list = Box::new(|| Vec::new()) as Box<dyn Fn() -> Vec<u8>>;

    println!("{} {sum} {} {:?}", three(), five(), list());
    drop(unit);
    ends()
}

#[cfg(literal)]
fn literal() -> Count {
    Box::new(|| 5) as Count
}
#[cfg(nested)]
fn nested() -> Box<dyn Fn() -> Option<u8>> {
    Box::new(|| Some(5)) as Box<dyn Fn() -> Option<u8>>
}
#[cfg(diverging)]
fn diverging() -> Box<dyn Fn()> {
    Box::new(|| panic!()) as Box<dyn Fn()>
}
