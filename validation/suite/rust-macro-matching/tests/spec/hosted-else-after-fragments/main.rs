//! An `expr` fragment is one operand. A `let` with an `else` block may
//! therefore have one that ends in `&&`, `||` or a brace, which it may not
//! when the tokens are written there.

macro_rules! check {
    ($value:expr) => {
        (|| {
            let true = $value else {
                return "else";
            };
            "then"
        })()
    };
}

macro_rules! first {
    ($value:expr, $other:expr) => {{
        let Some(value) = $value else {
            return $other;
        };
        value
    }};
}

/// The fragment passes through a second macro.
macro_rules! forward {
    ($value:expr) => {
        check!($value)
    };
}

struct Pair {
    left: Option<u8>,
}

fn braces(left: Option<u8>) -> u8 {
    first!(Pair { left }.left, 7) + first!(if left == Some(1) { None } else { left }, 8)
}

fn block() -> u8 {
    first!({ Some(3) }, 0)
}

/// The same tokens without a fragment around them. They are parsed only
/// where the macro is invoked.
#[allow(unused_macros)]
macro_rules! written {
    (operator) => {
        fn operator(a: bool, b: bool) {
            let true = a && b else { return };
        }
    };
    (brace) => {
        fn brace(left: Option<u8>) {
            let Pair { left: Some(_) } = Pair { left } else { return };
        }
    };
}

#[cfg(operator)]
written!(operator);
#[cfg(brace)]
written!(brace);

fn main() {
    let (yes, no) = (true, false);
    println!("{} {}", check!(yes && yes), check!(yes && no));
    println!("{} {}", check!(no || yes), check!(no || no));
    println!("{} {}", forward!(yes && !no), forward!(no || no && yes));
    println!("{} {} {}", braces(Some(5)), braces(Some(1)), braces(None));
    println!("{}", block());
}
