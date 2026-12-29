//! Without overflow checks a `const fn` wraps in a constant as it does in the
//! program. The code of the constant itself has the checks always.
#![allow(dead_code)]

const fn add(a: u8, b: u8) -> u8 {
    a + b
}

const fn all(a: i8, b: i8) -> [i8; 6] {
    let mut product = a;
    product *= b;
    [a + b, a - b, a * b, -a, a << (b as u32 + 8), product]
}

const fn sized<T>(count: u8) -> u8 {
    count + size_of::<T>() as u8
}

const fn divide(a: i8, b: i8) -> i8 {
    a / b
}

const fn remainder(a: i8, b: i8) -> i8 {
    a % b
}

#[cfg(BLOCK)]
const fn block() -> u8 {
    const {
        let x = 200u8;
        x + x
    }
}

/// The checks are off where `debug_assertions` are.
#[cfg(debug_assertions)]
mod wrapped {
    pub const ALL: [[i8; 6]; 2] = [[-126, 126, 0, -128, 0, 0], [-66, 10, 40, -100, -112, 40]];
    pub const SIZED: u8 = 44;
    pub const LENGTH: usize = 4;
}
#[cfg(not(debug_assertions))]
mod wrapped {
    pub const ALL: [[i8; 6]; 2] = [super::all(-128, 2), super::all(100, 90)];
    pub const SIZED: u8 = super::sized::<[u8; 100]>(200);
    pub const LENGTH: usize = [0u8; super::add(200, 60) as usize].len();
}

struct Four([u8; wrapped::LENGTH]);

fn is_wrapped(x: u8) -> bool {
    matches!(x, wrapped::SIZED)
}

#[cfg(INITIALIZER)]
const A: u8 = {
    let x = 200u8;
    x + x
};
#[cfg(DIVISION)]
const B: i8 = divide(-128, -1);
#[cfg(REMAINDER)]
const C: i8 = remainder(1, 0);
#[cfg(BLOCK)]
const D: u8 = block();
#[cfg(POWER)]
const E: i8 = 100i8.pow(3);
#[cfg(UNCHECKED_LENGTH)]
struct F([u8; { 200u8 + size_of::<[u8; 100]>() as u8 } as usize]);

fn main() {
    println!("{:?}", wrapped::ALL);
    println!("{} {}", size_of::<Four>(), is_wrapped(44));
}
