//! A library for C over the crate that carries its C libraries.
#[unsafe(no_mangle)]
pub extern "C" fn shown_twice(n: i32) -> i32 {
    carried::twice(n)
}

#[unsafe(no_mangle)]
pub extern "C" fn shown_objects() -> i32 {
    carried::objects()
}
