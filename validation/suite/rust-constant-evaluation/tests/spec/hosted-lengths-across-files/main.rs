//! Lengths and constant arguments that need functions of other files. The
//! length in `shapes` reads through a pointer, which only the evaluation of the
//! whole program decides. The headers of all impls come before it, and theirs
//! use a function that was checked earlier.
mod numbers;
mod shapes;
mod tables;

fn main() {
    let first = <u8 as shapes::Table>::Row::default();
    println!("{} {}", shapes::length(&[0; 3]), first.len());
    println!("{} {}", tables::Sized::<{ shapes::same(1) }>.size(), tables::ONE);
}
