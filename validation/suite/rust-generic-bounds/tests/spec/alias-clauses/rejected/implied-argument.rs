trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
}

fn within<'x, T: 'x>(_: &'x u8, _: T) {}
fn forever<T: 'static>(_: T) {}

fn f<'x, 'y, S: Source>(_: &'static S::Out<'y>, value: S::Out<'x>) {
    let value: S::Out<'_> = value;
    forever(value)
}

fn main() {}
