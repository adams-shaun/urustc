//! An attribute can stand on a statement, a method's receiver or an element of
//! a list, not on another expression. A tool's attribute is refused on the
//! elements too, and as an inner attribute.

#[rustfmt::skip]
fn sum(list: &[u8]) -> u32 { list.iter().map(|&n| u32::from(n)).sum() }

fn sign(n: i32) -> &'static str {
    #[allow(clippy::comparison_chain)]
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

fn pick(n: u8) -> &'static str {
    match n {
        0 => "none",
        #[rustfmt::skip]
        _ => { #[allow(unused_parens)] { ("some") } }
    }
}

fn bytes() -> Vec<u8> {
    vec![
        #[cfg(all())]
        8,
        #[cfg(not(all()))]
        4,
        #[cfg(any())]
        99,
        1,
    ]
}

fn length(text: String) -> usize {
    #[allow(clippy::needless_return)]
    return text.trim().len();
}

macro_rules! quiet {
    ($e:expr) => {
        #[allow(unused_must_use)]
        $e
    };
}

#[cfg(field)]
fn refused(n: u8) -> std::ops::Range<u8> {
    std::ops::Range {
        start: #[allow(unused_parens)]
        (n),
        end: 9,
    }
}

#[cfg(block)]
fn refused(n: u8) -> u8 {
    let next = {
        #![allow(arithmetic_overflow)]
        n + 1
    };
    next
}

// Also where the attribute itself is not in effect.
#[cfg(removed)]
fn refused(n: u8) -> u8 {
    let next = #[cfg_attr(any(), allow(unused_parens))]
    (n);
    next
}

#[cfg(tool)]
fn refused(n: u8) -> u8 {
    #[rustfmt::skip]
    { n+1 }
}

#[cfg(argument)]
fn refused(n: u8) -> u32 {
    sum(#[rustfmt::skip] &[n,1])
}

fn main() {
    quiet!(Err::<u8, u8>(1));
    println!(
        "{} {}",
        sum(
            #[allow(clippy::needless_borrow)]
            &bytes()
        ),
        sum(&[1, 2])
    );
    println!("{} {} {}", sign(-1), sign(0), sign(1));
    println!("{} {} {}", pick(0), pick(1), length(" ab ".to_string()));
}
