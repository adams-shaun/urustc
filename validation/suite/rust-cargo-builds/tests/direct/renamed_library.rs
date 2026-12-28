// `--remap-path-prefix` decides what this file is called in every crate that
// has its code: generic functions are compiled in the crate that calls them.
use std::panic::Location;

pub const FILE: &str = file!();

#[track_caller]
fn caller() -> &'static Location<'static> {
    Location::caller()
}

pub fn location<T>(_: T) -> &'static Location<'static> {
    caller()
}

pub fn check<T: PartialEq>(left: T, right: T) {
    assert!(left == right, "the values differ");
}
