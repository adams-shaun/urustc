trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
}

fn within<'x, T: 'x>(_: &'x u8, _: T) {}
fn forever<T: 'static>(_: T) {}

fn f<'x, S: Source>(value: S::Out<'x>)
where for<'a> S::Out<'a>: 'a {
    forever(value)
}

fn main() {}
