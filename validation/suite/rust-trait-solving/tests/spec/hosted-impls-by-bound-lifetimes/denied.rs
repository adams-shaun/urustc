#![deny(coherence_leak_check)]

trait Lives {}

impl Lives for for<'a> fn(&'a str) -> &'a str {}
impl Lives for for<'a> fn(&'a str) -> &'static str {}

fn main() {}
