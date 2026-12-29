//! A crate whose generic function names a constant on one path.

struct Checked<T, const N: usize>([T; N]);

impl<T, const N: usize> Checked<T, N> {
    const FIRST: usize = N - 1;
}

pub const fn first_or<T, const N: usize>(first: bool) -> usize {
    if first { Checked::<T, N>::FIRST } else { N + 1 }
}
