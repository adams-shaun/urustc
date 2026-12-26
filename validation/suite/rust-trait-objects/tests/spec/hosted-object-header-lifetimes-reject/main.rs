// The implementation keeps what it is given for a static answer only. Its
// object type names the same `R`, which here borrows a local variable.

trait Answer<R> {
    fn answer(&self) -> R;
}

trait Keep<T: ?Sized, R> {
    fn keep(self);
}

struct Source;

impl<R: 'static> Keep<dyn Answer<R>, R> for Source {
    fn keep(self) {}
}

fn keep<T: ?Sized, R, S: Keep<T, R>>(source: S, _given: R) {
    source.keep();
}

fn main() {
    let count = 5;
    keep(Source, &count);
}
