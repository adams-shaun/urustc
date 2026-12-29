fn call(function: impl Fn(u64) -> u64) -> u64 {
    function(10) + function(20)
}

pub fn twice<T: Copy + Into<u64>>(input: T) -> u64 {
    call(
        #[inline(never)]
        |value| value + 2 * input.into(),
    )
}

pub fn checked<T: Copy + Into<u64>>(input: T) -> u64 {
    call(
        #[cold]
        |value| value + 3 * input.into(),
    )
}
