//! `extern $abi` takes the fragment of a `literal` or an `expr` matcher,
//! wherever a convention is written.

macro_rules! add {
    ($abi:literal, $name:ident, $amount:expr) => {
        extern $abi fn $name(value: i32) -> i32 {
            value + $amount
        }
    };
}

macro_rules! foreign {
    ($abi:literal) => {
        unsafe extern $abi {
            safe fn abs(value: i32) -> i32;
        }
    };
}

macro_rules! pointer {
    ($abi:literal) => { extern $abi fn(i32) -> i32 };
}

macro_rules! methods {
    ($abi:literal, $written:tt) => {
        impl Counter {
            extern $abi fn next(&self) -> i32 {
                self.0 + 1
            }
        }

        trait Fixed {
            extern $written fn fixed() -> i32 {
                9
            }
        }
    };
}

macro_rules! by_expression {
    ($abi:expr, $name:ident) => {
        extern $abi fn $name() -> usize {
            stringify!($name).len()
        }
    };
}

/// A literal passes through a second macro as an expression.
macro_rules! forward {
    ($abi:literal) => { by_expression!($abi, forwarded); };
}

struct Counter(i32);

add!("C", one, 1);
add!(r"C", two, 2);
foreign!("C");
methods!("C", "C");
by_expression!("C", direct);
forward!("C");

impl Fixed for Counter {}

#[cfg(number)]
add!(1, number, 1);
#[cfg(unknown)]
add!("nope", unknown, 1);

fn main() {
    let function: pointer!("C") = one;
    println!("{} {} {}", function(1), two(1), abs(-4));
    println!("{} {}", Counter(2).next(), Counter::fixed());
    println!("{} {}", direct(), forwarded());
}
