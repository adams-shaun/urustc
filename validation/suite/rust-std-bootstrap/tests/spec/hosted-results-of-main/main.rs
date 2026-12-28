// `main` is called without a location and is not polled. Its result is one of
// the types that `Termination` covers, which a check without a program reports
// too.
#[cfg(not(any(tracked, asynchronous, number, option)))]
fn main() -> Result<(), std::num::ParseIntError> {
    println!("{}", "12".parse::<u8>()?);
    Ok(())
}

#[cfg(tracked)]
#[track_caller]
fn main() {}

#[cfg(asynchronous)]
async fn main() {}

#[cfg(number)]
fn main() -> u8 {
    1
}

#[cfg(option)]
fn main() -> Option<()> {
    None
}
