use std::panic::Location;

pub const FILE: &str = file!();

pub fn location<T>(_: T) -> &'static Location<'static> {
    #[track_caller]
    fn caller() -> &'static Location<'static> {
        Location::caller()
    }
    caller()
}
