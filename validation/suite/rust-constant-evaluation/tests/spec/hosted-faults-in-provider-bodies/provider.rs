pub const fn pick<const N: usize>(from: &[u8; N], at: usize) -> u8 {
    from[at]
}

pub struct Check<const N: usize>;

impl<const N: usize> Check<N> {
    pub const LARGE: usize = {
        assert!(N > 3, "too small");
        N
    };
}

pub fn checked<const N: usize>() -> usize {
    Check::<N>::LARGE
}

pub fn wide<T>() -> usize {
    const { assert!(size_of::<T>() > 4) };
    size_of::<T>()
}
