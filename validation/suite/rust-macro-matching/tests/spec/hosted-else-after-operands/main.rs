//! Only a written `}` before the `else` of `let ... else` is refused, not the
//! end of a fragment that is the last operand of the initializer.

macro_rules! unless {
    ($e:expr) => {
        let true = !$e else {
            return "true";
        };
    };
}

macro_rules! masked {
    ($e:block, $mask:expr) => {
        let 1 = $mask & $e else {
            return "even";
        };
    };
}

macro_rules! borrowed {
    ($e:expr) => {
        let [_, ..] = &*$e else {
            return "empty";
        };
    };
}

#[cfg(tokens)]
macro_rules! written {
    ($e:tt) => {
        let true = !$e else {
            return;
        };
    };
}

fn check(a: bool, b: bool) -> &'static str {
    unless!({ a && b });
    "false"
}

fn odd(n: u8) -> &'static str {
    masked!({ n + 2 }, 1);
    "odd"
}

fn filled(n: usize) -> &'static str {
    borrowed!(match n {
        0 => vec![],
        n => vec![0; n],
    });
    "filled"
}

#[cfg(written)]
macro_rules! written {
    ($e:expr) => {
        let true = !{ $e } else {
            return;
        };
    };
}

#[cfg(written)]
fn refused(a: bool) {
    written!(a);
}

#[cfg(tokens)]
fn refused(a: bool) {
    written!({ a });
}

#[cfg(nested)]
macro_rules! last {
    ($e:expr) => {
        let true = $e & { true } else {
            return;
        };
    };
}

#[cfg(nested)]
fn refused(a: bool) {
    last!({ a });
}

fn main() {
    println!("{} {}", check(true, true), check(true, false));
    println!("{} {}", odd(1), odd(2));
    println!("{} {}", filled(0), filled(2));
}
