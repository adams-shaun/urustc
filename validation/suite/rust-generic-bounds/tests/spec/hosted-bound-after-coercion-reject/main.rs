// Passing `&self.0` to `Clone::clone` asks whether `T` unsizes, which
// declares the library's `Unsize`. The bounds of the bodies after it are
// still checked.

trait Mark {}

struct Need<T: Mark>(T);

struct Generic<T>(T);

impl<T: Clone> Clone for Generic<T> {
    fn clone(&self) -> Self {
        Generic(Clone::clone(&self.0))
    }
}

fn wrong() {
    let _none: Option<Need<String>> = None;
}

fn main() {
    assert!(Generic(1).clone().0 == 1);
    wrong();
}
