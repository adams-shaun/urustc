trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
}

fn within<'x, T: 'x>(_: &'x u8, _: T) {}
fn forever<T: 'static>(_: T) {}

fn f<'x, 'y, S: Source>(at: &'y u8, value: S::Pair<'x, 'y>)
where for<'a, 'b> S::Pair<'a, 'b>: 'a {
    within::<'y, _>(at, value)
}

fn main() {}
