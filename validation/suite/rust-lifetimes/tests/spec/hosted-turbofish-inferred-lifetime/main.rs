struct Wrap<T>(Vec<T>);

impl<T> core::iter::FromIterator<T> for Wrap<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

trait Gather: Iterator + Sized {
    fn gather<A, B: core::iter::FromIterator<Self::Item>>(self) -> B {
        self.collect()
    }
}

impl<I: Iterator> Gather for I {}

fn check(local: &[String]) -> (usize, usize) {
    let v = core::iter::once("static")
        .chain(local.iter().map(String::as_str))
        .collect::<Vec<_>>();
    let w = core::iter::once("static")
        .chain(local.iter().map(String::as_str))
        .gather::<u8, Wrap<_>>();
    (v.len() + v[1].len(), w.0.len() + w.0[0].len())
}

fn main() {
    let s = vec![String::from("abc")];
    let (a, b) = check(&s);
    println!("{a} {b}");
}
