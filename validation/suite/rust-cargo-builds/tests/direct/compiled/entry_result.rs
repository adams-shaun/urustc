// A check makes no program and still looks at the entry function.
#[cfg(result)]
fn main() -> Result<(), std::fmt::Error> {
    Ok(())
}

#[cfg(number)]
fn main() -> u8 {
    1
}

#[cfg(asynchronous)]
async fn main() {}
