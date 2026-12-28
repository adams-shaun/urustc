#[unsafe(no_mangle)]
pub extern "C" fn wrapped(n: i32) -> i32 {
    wrap::both(n)
}
