use std::arch::asm;
use std::hint::black_box;

// All inputs of a block arrive at once. When two of them have to change
// places, a compiler needs a third register for the time between, and that
// one may be the register of another input. Each block below names RSI, RDI
// and R10, or RDX, RAX and R10; R10 and R11 are what a compiler likes to keep
// for itself.

// The arguments are in RDI and RSI, and the block wants them the other way.
#[inline(never)]
fn weighted(a: u64, b: u64, c: u64, d: u64) -> u64 {
    let sum: u64;
    unsafe {
        asm!(
            "lea rax, [rdi + 2*rsi]",
            "lea rax, [rax + 4*r10]",
            "lea rax, [rax + 8*r11]",
            out("rax") sum,
            in("rsi") a,
            in("rdi") b,
            in("r11") c,
            in("r10") d,
            options(pure, nomem, nostack),
        );
    }
    sum
}

// The value for R10 is one of those that change places.
#[inline(never)]
fn one_twice(a: u64, b: u64) -> u64 {
    let sum: u64;
    unsafe {
        asm!(
            "lea rax, [rdi + 2*rsi]",
            "lea rax, [rax + 4*r10]",
            out("rax") sum,
            in("rsi") a,
            in("rdi") b,
            in("r10") a,
            options(pure, nomem, nostack),
        );
    }
    sum
}

// The halves of a product come back in RAX and RDX, and the division wants
// them exchanged. Its divisor goes to R10.
#[inline(never)]
fn product_and_quotient(a: u64, b: u64, divisor: u64) -> (u64, u64) {
    let (low, high): (u64, u64);
    let (quotient, remainder): (u64, u64);
    unsafe {
        asm!(
            "mul {}",
            in(reg) b,
            inout("rax") a => low,
            out("rdx") high,
            options(pure, nomem, nostack),
        );
        asm!(
            "div r10",
            in("r10") divisor,
            inout("rdx") low => remainder,
            inout("rax") high => quotient,
            options(pure, nomem, nostack),
        );
    }
    (quotient, remainder)
}

fn main() {
    let [a, b, c, d] = black_box([1, 10, 100, 1000]);
    println!("{}", weighted(a, b, c, d));
    println!("{}", one_twice(a, b));
    println!("{:?}", product_and_quotient(black_box(3), black_box(4), black_box(100)));
}
