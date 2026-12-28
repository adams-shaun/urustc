//! A bound with a binder names a trait whose supertrait has a binder too.
//! `T: for<'b> Reads<'b>` with `trait Reads<'b>: for<'a> Joins<'a, 'b>` gives
//! `T: for<'a, 'b> Joins<'a, 'b>`: two lifetimes, not one.

trait Joins<'a, 'b> {
    fn second(&self, first: &'a mut &'b str, second: &'b str) -> &'b str;
}

trait Reads<'b>: for<'a> Joins<'a, 'b> {}

/// One lifetime for both parts.
trait Even<'b>: Joins<'b, 'b> {}

struct Longer;

impl<'a, 'b> Joins<'a, 'b> for Longer {
    fn second(&self, first: &'a mut &'b str, second: &'b str) -> &'b str {
        if second.len() > first.len() {
            *first = second;
        }
        *first
    }
}

impl<'b> Reads<'b> for Longer {}
impl<'b> Even<'b> for Longer {}

fn every<T: for<'a, 'b> Joins<'a, 'b>>(reader: &T, words: &[&str]) -> usize {
    let mut best = "";
    for word in words {
        reader.second(&mut best, word);
    }
    best.len()
}

/// The first lifetime is shorter than the second one in every call.
fn longest<'b, T: for<'x> Reads<'x>>(reader: &T, words: &[&'b str]) -> &'b str {
    let mut best = "";
    for word in words {
        reader.second(&mut best, word);
    }
    println!("{}", every(reader, words));
    best
}

fn reader() -> impl for<'b> Reads<'b> {
    Longer
}

fn equal<T: for<'b> Even<'b>>(_reader: &T) {
    #[cfg(same)]
    every(_reader, &[]);
}

fn main() {
    let words = ["a", "borrow", "of", "words"];
    println!("{}", longest(&Longer, &words));
    println!(
        "{} {}",
        longest(&reader(), &words[2..]),
        every(&reader(), &words)
    );
    equal(&Longer);
    #[cfg(shorter)]
    {
        let kept = {
            let word = String::from("dropped");
            longest(&Longer, &[&word])
        };
        println!("{kept}");
    }
}
