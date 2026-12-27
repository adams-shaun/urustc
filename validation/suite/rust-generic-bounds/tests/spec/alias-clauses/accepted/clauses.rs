fn check(ok: bool) { if !ok { let _ = fail(0); } }
fn fail(x: u8) -> u8 { 1 / x }

trait Source {
    type Out<'a>;
    type Pair<'a, 'b>;
    fn out<'a>(&self, from: &'a u8) -> Self::Out<'a>;
    fn read(out: Self::Out<'_>) -> u8;
}

struct Copied;
impl Source for Copied {
    type Out<'a> = u8;
    type Pair<'a, 'b> = &'a u8;
    fn out<'a>(&self, from: &'a u8) -> u8 { *from }
    fn read(out: u8) -> u8 { out }
}

fn within<'x, T: 'x>(_: &'x u8, value: T) -> T { value }
fn forever<T: 'static>(value: T) -> T { value }

// Each lifetime's own type outlives it.
fn own<'x, S: Source>(at: &'x u8, value: S::Out<'x>) -> S::Out<'x>
where for<'a> S::Out<'a>: 'a {
    within(at, value)
}

// Every lifetime's type outlives everything.
fn every<'x, S: Source>(value: S::Out<'x>) -> S::Out<'x>
where for<'a> S::Out<'a>: 'static {
    forever(value)
}

// The first of two lifetimes, whatever the second is.
fn first<'x, 'y, S: Source>(at: &'x u8, value: S::Pair<'x, 'y>) -> S::Pair<'x, 'y>
where for<'a, 'b> S::Pair<'a, 'b>: 'a {
    within(at, value)
}

// One named lifetime's type, by way of a type the body infers.
fn named<'x, 'y, S: Source>(_: &'y u8, value: S::Out<'x>) -> S::Out<'x>
where S::Out<'x>: 'static {
    let value: S::Out<'_> = value;
    (move || forever(value))()
}

fn main() {
    let x = 7;
    let s = Copied;
    check(Copied::read(own::<Copied>(&x, s.out(&x))) == 7);
    check(Copied::read(every::<Copied>(s.out(&x))) == 7);
    check(*first::<Copied>(&x, &x) == 7);
    check(Copied::read(named::<Copied>(&x, s.out(&x))) == 7);
}
