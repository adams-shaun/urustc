trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
}

fn within<'x, T: 'x>(_: &'x u8, _: T) {}
fn forever<T: 'static>(_: T) {}

fn f<T>(value: T)
where for<'a> &'a T: 'a {
    forever(value)
}

fn main() {}
