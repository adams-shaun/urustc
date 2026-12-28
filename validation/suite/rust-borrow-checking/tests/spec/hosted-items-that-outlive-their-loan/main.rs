// `Item<'a>` names the loan of `next`, so the owner stays borrowed while an item
// lives, unless a clause says that every item outlives `'static`. The bound
// `'a` that the trait declares does not get in its way.
trait Source {
    type Item<'a>: 'a
    where
        Self: 'a;
    fn next<'a>(&'a mut self) -> Self::Item<'a>;
    fn rewind(&mut self);
}

struct Numbers {
    at: u32,
}

impl Source for Numbers {
    type Item<'a> = u32;
    fn next<'a>(&'a mut self) -> u32 {
        self.at += 1;
        self.at
    }
    fn rewind(&mut self) {
        self.at = 0;
    }
}

fn two<S: Source>(source: &mut S) -> [u32; 2]
where
    for<'x> S::Item<'x>: Into<u32> + 'static,
{
    let first = source.next();
    source.rewind();
    [source.next().into(), first.into()]
}

trait Owned: 'static {}

impl Owned for u32 {}

fn last<S: Source>(source: &mut S, count: u32) -> Option<u32>
where
    for<'x> S::Item<'x>: Into<u32> + Owned,
{
    let mut last = None;
    for _ in 0..count {
        last = Some(source.next());
    }
    source.rewind();
    last.map(Into::into)
}

#[cfg(declared_bound)]
fn wrong<S: Source>(source: &mut S) {
    let first = source.next();
    source.rewind();
    drop(first);
}

#[cfg(static_owner)]
fn wrong<S: Source + 'static>(source: &mut S) {
    let first = source.next();
    source.rewind();
    drop(first);
}

#[cfg(one_lifetime)]
fn wrong<'c, S: Source + 'c>(source: &mut S)
where
    S::Item<'c>: 'static,
{
    let first = source.next();
    source.rewind();
    drop(first);
}

fn main() {
    let mut numbers = Numbers { at: 5 };
    println!("{:?}", two(&mut numbers));
    println!("{:?} {}", last(&mut numbers, 3), numbers.at);
}
