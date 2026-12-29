use std::process::{ExitCode, Termination};

pub struct Report<T>(T);

impl Termination for Report<fn(&'static str) -> u8> {
    fn report(self) -> ExitCode {
        ExitCode::from((self.0)("done"))
    }
}

pub trait Ends {
    type With;
}

impl Ends for u8 {
    type With = Report<fn(&'static str) -> u8>;
}

fn say(text: &str) -> u8 {
    println!("{text}");
    0
}

pub fn run() -> <u8 as Ends>::With {
    println!("running");
    Report(say)
}

pub fn generic<T>() {}

pub fn sized<const N: usize>() {}

pub fn clause()
where
    String: Clone,
{
}

#[track_caller]
pub fn tracked() {}

pub async fn later() {}

pub fn asks(_: u8) {}

// This function takes text of any lifetime. The result of `run` doesn't.
pub fn lent() -> Report<fn(&str) -> u8> {
    Report(say)
}

pub fn text() -> &'static str {
    "no exit code"
}
