trait Source {
    type Out: Copy;
    fn out(self) -> Self::Out;
}
impl<'q> Source for &'q u8 {
    type Out = &'q u8;
    fn out(self) -> &'q u8 { self }
}

// The result holds what `S = &'q u8` borrows, and nothing says `'q: 'a`.
fn make<'a, 'b, S: Source>(s: S) -> impl Copy + 'a + 'b
where S::Out: 'a + 'b {
    s.out()
}

fn take<T>(_: T) {}

fn main() {
    let kept;
    {
        let v = 42;
        kept = make(&v);
    }
    take(kept);
}
