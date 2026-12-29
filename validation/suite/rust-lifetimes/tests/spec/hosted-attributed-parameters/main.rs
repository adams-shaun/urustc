use std::fmt::Debug;

/// Attributes stand before lifetime, type and const parameters alike.
struct Window<#[allow(dead_code)] 'a: 'b, 'b, #[allow(dead_code)] T: 'a, const N: usize> {
    all: &'a [T],
    seen: &'b [T; N],
}

impl<#[allow(unused)] 'a: 'b, 'b, #[allow(unused)] T: Debug, #[allow(unused)] const N: usize>
    Window<'a, 'b, T, N>
{
    fn show(&self) -> String {
        format!("{:?} of {:?}, {N}", self.seen, self.all)
    }
}

/// The bound of the attributed parameter lets the borrow shorten.
fn shorten<#[allow(unused)] 'a: 'b, 'b>(text: &'a str) -> &'b str {
    text
}

fn keep<#[allow(unused)] T: 'static>(value: T) -> T {
    value
}

trait Holds<#[allow(unused)] T: 'static> {
    fn hold(value: T) -> T;
}

impl Holds<u8> for u8 {
    fn hold(value: u8) -> u8 {
        value
    }
}

#[cfg(header)]
impl<'a> Holds<&'a u8> for u8 {
    fn hold(value: &'a u8) -> &'a u8 {
        value
    }
}

fn call<F>(function: F) -> u8
where
    F: for<#[cfg(all())] 'a, #[cfg(any())] 'b> Fn(&'a u8) -> &'a u8,
{
    *function(&7)
}

fn main() {
    let all = [1, 2, 3];
    println!(
        "{}",
        Window {
            all: &all,
            seen: &[2]
        }
        .show()
    );
    println!(
        "{} {} {}",
        shorten("text"),
        keep(1),
        <u8 as Holds<u8>>::hold(2)
    );
    println!("{}", call(|value| value));
    #[cfg(function)]
    {
        let local = 1;
        keep(&local);
    }
}
