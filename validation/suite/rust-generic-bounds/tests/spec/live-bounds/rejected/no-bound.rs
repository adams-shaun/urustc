trait Source {
    type Open<'a> where Self: 'a;
    fn open<'a>(&'a mut self) -> Self::Open<'a>;
}

fn take<T>(_: T) {}

fn f<S: Source>(s: &mut S) {
    let x = s.open();
    let y = s.open();
    take((x, y));
}

fn main() {}
