//! Nothing in the library `relay` calls into this crate. Only the program does.
#[unsafe(no_mangle)]
pub extern "C" fn idle_minutes() -> i32 {
    if cfg!(late) { 120 } else { 90 }
}
