trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
}

fn within<'x, T: 'x>(_: &'x u8, _: T) {}
fn forever<T: 'static>(_: T) {}

fn f<'x, 'y, S: Source>(_: &'y u8, value: S::Out<'x>)
where S::Out<'y>: 'static {
    let value: S::Out<'_> = value;
    forever(value)
}

fn main() {}
