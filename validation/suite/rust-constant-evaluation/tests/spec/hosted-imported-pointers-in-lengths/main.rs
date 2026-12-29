//! The functions of another crate whose unsafe code a length runs. The
//! client's compiler finds a mistake in one of them, also when the crate that
//! has it never runs it.

struct Words(
    [u8; tables::sum(&[1, 2, 3])],
    [u8; tables::aligned(&tables::Aligned([2, 0, 0, 0]))],
);

#[cfg(EXPIRED)]
struct Wrong([u8; tables::expired()]);

#[cfg(GENERIC)]
struct Wrong([u8; tables::kept(4usize)]);

#[cfg(UNALIGNED)]
struct Wrong([u8; tables::wide(&[1, 0, 0, 0])]);

fn main() {
    let words = Words([1; 6], [1; 2]);
    println!("{} {}", words.0.len(), words.1.len());
}
