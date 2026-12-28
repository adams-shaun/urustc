#[inline]
pub async fn library(input: u32) -> u32 {
    input + 6
}

#[inline(never)]
pub async fn library_never<T>(input: T) -> T {
    input
}
