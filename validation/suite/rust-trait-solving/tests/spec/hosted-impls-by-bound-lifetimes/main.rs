//! Implementations whose headers differ only in where a bound lifetime
//! appears coexist, and each type gets its own. The compiler warns that a
//! later version may refuse them.
#![allow(coherence_leak_check)]

/// How long the results of a callback live.
trait Lives {
    const RESULT: &'static str;
}

impl Lives for for<'a> fn(&'a str) -> &'a str {
    const RESULT: &'static str = "as long as its input";
}

impl Lives for for<'a> fn(&'a str) -> &'static str {
    const RESULT: &'static str = "forever";
}

/// A type parameter stands for one type, which names no lifetime of a
/// binder around it.
trait Takes {
    fn takes(&self) -> &'static str;
}

impl<T> Takes for fn(T) {
    fn takes(&self) -> &'static str {
        "one type"
    }
}

impl<T> Takes for for<'a> fn(&'a T) {
    fn takes(&self) -> &'static str {
        "any lifetime"
    }
}

/// Reached through another implementation's condition.
struct Wrapped<T>(T);

impl<T: Takes> Takes for Wrapped<T> {
    fn takes(&self) -> &'static str {
        self.0.takes()
    }
}

fn result<T: Lives>(_: T) -> &'static str {
    T::RESULT
}

fn main() {
    println!("{}", result::<fn(&str) -> &str>(|text| text));
    println!("{}", result::<fn(&str) -> &'static str>(|_| "name"));

    let one: fn(&'static u8) = |_| ();
    let any: fn(&u8) = |_| ();
    println!("{}, {}", one.takes(), any.takes());
    println!("{}, {}", Wrapped(one).takes(), Wrapped(any).takes());
}
