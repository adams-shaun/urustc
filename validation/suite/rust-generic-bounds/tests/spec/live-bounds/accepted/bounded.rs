fn check(ok: bool) { if !ok { let _ = fail(0); } }
fn fail(x: u8) -> u8 { 1 / x }

trait Always: 'static {}
impl Always for u8 {}

trait Source {
    type First<'a, 'b>: 'a;
    type Never<'a>: Always where Self: 'a;
    type Open<'a> where Self: 'a;
    fn first<'a, 'b>(&self, a: &'a u8, b: &'b mut u8) -> Self::First<'a, 'b>;
    fn never<'a>(&'a mut self) -> Self::Never<'a>;
    fn open<'a>(&'a mut self) -> Self::Open<'a>;
}

struct Count(u8);
impl Source for Count {
    type First<'a, 'b> = &'a u8;
    type Never<'a> = u8;
    type Open<'a> = u8;
    fn first<'a, 'b>(&self, a: &'a u8, b: &'b mut u8) -> &'a u8 {
        *b += 1;
        a
    }
    fn never<'a>(&'a mut self) -> u8 {
        self.0 += 1;
        self.0
    }
    fn open<'a>(&'a mut self) -> u8 {
        self.0 += 1;
        self.0
    }
}

fn take<T>(_: T) {}

// `First<'a, 'b>: 'a` holds nothing of `'b`.
fn one<S: Source>(s: &S) -> u8 {
    let a = 1;
    let mut b = 2;
    let kept = s.first(&a, &mut b);
    b += 1;
    take(kept);
    b
}

// `Always: 'static`: nothing of the receiver's borrow.
fn all<S: Source>(s: &mut S) {
    let x = s.never();
    let y = s.never();
    take((x, y));
}

// Only this function's callers promise that.
fn promised<S: Source>(s: &mut S)
where for<'a> S::Open<'a>: 'static {
    let x = s.open();
    let y = s.open();
    take((x, y));
}

fn main() {
    let mut s = Count(0);
    check(one(&s) == 4);
    all(&mut s);
    promised(&mut s);
    check(s.0 == 4);
}
