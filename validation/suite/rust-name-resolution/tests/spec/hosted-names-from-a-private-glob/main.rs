//! A client cannot name what a library imports for itself. The names are there,
//! but private.
#[cfg(import)]
use middle::Square;

fn main() {
    println!("{} {}", middle::around(3), middle::inner::twice(5));
    #[cfg(value)]
    println!("{}", middle::SIDES);
    #[cfg(function)]
    println!("{}", middle::area(&shapes::Square(1)));
}
