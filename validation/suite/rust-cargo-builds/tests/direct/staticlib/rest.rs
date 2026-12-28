//! An archive is made again when a crate in it changes.
#[unsafe(no_mangle)]
pub extern "C" fn rest_hours() -> i32 {
    idle::idle_minutes() / 60
}
