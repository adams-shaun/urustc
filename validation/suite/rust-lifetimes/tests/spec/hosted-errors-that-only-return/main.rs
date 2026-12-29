// `Err(e)?` has no value where nothing asks for one, but its error leaves the
// function all the same: what the result's type needs of it is required.

struct Wrong<'a>(&'a str);

impl<'a> From<&'a str> for Wrong<'a> {
    fn from(word: &'a str) -> Self {
        Wrong(word)
    }
}

fn check(word: &str) -> Result<usize, &str> {
    if word.len() > 4 {
        Err(&word[..4])?;
    }
    Ok(word.len())
}

fn check_wrapped(word: &str) -> Result<usize, Wrong<'_>> {
    if word.is_empty() {
        Err("empty")?;
    }
    Ok(check(word)?)
}

#[cfg(local)]
fn local<'a>(word: &str) -> Result<usize, &'a str> {
    let upper = word.to_uppercase();
    Err(&upper[..])?;
    Ok(1)
}

#[cfg(wrapped)]
fn wrapped<'a>(word: &str) -> Result<usize, Wrong<'a>> {
    let upper = word.to_uppercase();
    Err(&upper[..])?;
    Ok(1)
}

#[cfg(in_a_closure)]
fn in_a_closure<'a>(word: String) -> Result<usize, &'a str> {
    let run = || -> Result<usize, &'a str> {
        Err(&word[..])?;
        Ok(1)
    };
    run()
}

#[cfg(in_a_future)]
async fn in_a_future<'a>(word: String) -> Result<usize, &'a str> {
    Err(&word[..])?;
    Ok(1)
}

fn main() {
    for word in ["", "four", "fives"] {
        match check_wrapped(word) {
            Ok(count) => println!("{count}"),
            Err(Wrong(text)) => println!("wrong: {text}"),
        }
    }
    #[cfg(local)]
    let _ = local("word");
    #[cfg(wrapped)]
    let _ = wrapped("word");
    #[cfg(in_a_closure)]
    let _ = in_a_closure(String::new());
    #[cfg(in_a_future)]
    drop(in_a_future(String::new()));
}
