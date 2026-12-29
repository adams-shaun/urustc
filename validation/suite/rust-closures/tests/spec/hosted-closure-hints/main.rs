// The attributes of a closure are about the function that is its body.
use std::hint::black_box;

fn call(function: impl Fn(u32) -> u32) -> u32 {
    function(10) + function(20)
}

#[unsafe(no_mangle)]
pub fn closure_hinted(input: u32) -> u32 {
    call(
        #[inline]
        |value| value + input,
    )
}

#[unsafe(no_mangle)]
pub fn closure_always(input: u32) -> u32 {
    call(
        #[inline(always)]
        |value| value * input,
    )
}

#[unsafe(no_mangle)]
pub fn closure_never(input: u32) -> u32 {
    call(
        #[inline(never)]
        |value| value - input,
    )
}

// It is not likely to run.
#[unsafe(no_mangle)]
pub fn closure_cold(input: u32) -> u32 {
    call(
        #[cold]
        |value| value ^ input,
    )
}

// What is not optimized is not a part of another function either.
#[unsafe(no_mangle)]
pub fn closure_unoptimized(input: u32) -> u32 {
    call(
        #[optimize(none)]
        |value| value | input,
    )
}

#[unsafe(no_mangle)]
pub fn closure_plain(input: u32) -> u32 {
    call(|value| value & input)
}

// Those of another crate, which is compiled here for its type.
#[unsafe(no_mangle)]
pub fn closure_library(input: u32) -> u32 {
    hints::twice(input) as u32
}

#[unsafe(no_mangle)]
pub fn closure_library_cold(input: u32) -> u32 {
    hints::checked(input) as u32
}

#[cfg(OPPOSED)]
pub fn opposed() -> u32 {
    call(
        #[inline]
        #[optimize(none)]
        |value| value,
    )
}

#[cfg(INPUT)]
pub fn input() -> u32 {
    call(
        #[cold(yes)]
        |value| value,
    )
}

#[cfg(TWICE)]
pub fn twice() -> u32 {
    call(
        #[optimize(size)]
        #[optimize(speed)]
        |value| value,
    )
}

#[cfg(OWNER)]
pub fn owner() -> u32 {
    u32::max(
        #[optimize(size)]
        1,
        2,
    )
}

fn main() {
    let input = black_box(3);
    println!("{} {}", closure_hinted(input), closure_always(input));
    println!("{} {}", closure_never(input), closure_cold(input));
    println!("{} {}", closure_unoptimized(input), closure_plain(input));
    println!("{} {}", closure_library(input), closure_library_cold(input));
}
