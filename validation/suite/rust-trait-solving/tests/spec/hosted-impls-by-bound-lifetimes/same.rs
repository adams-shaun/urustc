//! The names of a binder's lifetimes and their order tell nothing apart.
trait Lives {}

impl Lives for for<'a, 'b> fn(&'a str, &'b str) -> &'a str {}
impl Lives for for<'x, 'y> fn(&'y str, &'x str) -> &'y str {}

fn main() {}
