trait Source {
    type First<'a, 'b>: 'a;
    fn first<'a, 'b>(&self, a: &'a mut u8, b: &'b u8) -> Self::First<'a, 'b>;
}

fn take<T>(_: T) {}

fn f<S: Source>(s: &S) {
    let mut a = 1;
    let b = 2;
    let kept = s.first(&mut a, &b);
    a = 3;
    take(kept);
    take(a);
}

fn main() {}
