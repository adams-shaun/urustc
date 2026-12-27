trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
}

fn within<'x, T: 'x>(_: &'x u8, _: T) {}
fn forever<T: 'static>(_: T) {}

fn f<'x, 'y, S: Source>(value: S::Pair<'x, 'y>)
where for<'a> S::Pair<'a, 'a>: 'static {
    forever(value)
}

fn main() {}
