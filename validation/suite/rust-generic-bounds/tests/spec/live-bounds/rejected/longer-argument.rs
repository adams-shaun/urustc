trait Source {
    type First<'a, 'b: 'a>: 'a;
    fn first<'a, 'b: 'a>(&self, a: &'a u8, b: &'b mut u8) -> Self::First<'a, 'b>;
}

fn take<T>(_: T) {}

fn f<S: Source>(s: &S) {
    let a = 1;
    let mut b = 2;
    let kept = s.first(&a, &mut b);
    b = 3;
    take(kept);
    take(b);
}

fn main() {}
