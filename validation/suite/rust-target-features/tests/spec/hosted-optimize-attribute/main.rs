//! `#[optimize]` asks for size, speed or no optimization of one function.
//! It is a hint: the program does the same with and without.

use std::pin::pin;
use std::task::{Context, Waker};

#[optimize(size)]
fn sum(values: &[u32]) -> u32 {
    values.iter().sum()
}

#[optimize(speed)]
#[inline(never)]
fn squares(values: &[u32]) -> u32 {
    values.iter().map(|value| value * value).sum()
}

#[optimize(none)]
fn plain(values: &[u32]) -> u32 {
    let mut result = 1;
    for value in values {
        result = result * 2 + value;
    }
    result
}

struct Counter(u32);

impl Counter {
    #[optimize(size)]
    fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

trait Name {
    #[optimize(speed)]
    fn name(&self) -> &'static str {
        "provided"
    }
}

impl Name for Counter {}

#[optimize(size)]
async fn later() -> u32 {
    5
}

#[cfg(unknown)]
#[optimize(banana)]
fn unknown() {}

#[cfg(empty)]
#[optimize]
fn empty() {}

#[cfg(twice)]
#[optimize(size, speed)]
fn twice() {}

#[cfg(owner)]
#[optimize(size)]
struct Owner;

#[cfg(inlined)]
#[optimize(none)]
#[inline(always)]
fn inlined() {}

fn main() {
    let values = [1, 2, 3, 4];
    println!("{} {} {}", sum(&values), squares(&values), plain(&values));
    let mut counter = Counter(6);
    println!("{} {} {}", counter.next(), counter.next(), counter.name());
    println!(
        "{:?}",
        pin!(later()).poll(&mut Context::from_waker(Waker::noop()))
    );
}
