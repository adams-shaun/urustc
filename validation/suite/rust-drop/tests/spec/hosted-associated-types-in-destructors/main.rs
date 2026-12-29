//! What the destruction of a value reads of an associated type `S::Item<'a>`
//! that the function does not know: nothing of `'a` when a clause says that it
//! outlives `'static`. A value that holds only `Copy` parts is not destroyed.
//! A vector is, and may read its elements' lifetimes, `Copy` or not.

trait Source {
    type Item<'a>
    where
        Self: 'a;

    fn next<'a>(&'a mut self) -> Self::Item<'a>;

    fn restart(&mut self);
}

struct Countdown {
    left: u32,
    text: String,
}

impl Source for Countdown {
    type Item<'a> = u32;

    fn next(&mut self) -> u32 {
        self.left -= 1;
        self.left
    }

    fn restart(&mut self) {
        self.left = 10;
        self.text.push('r');
    }
}

struct Held<'a, S: Source + 'a> {
    item: S::Item<'a>,
}

/// The vector is destroyed after `restart`.
fn collected<S: Source>(source: &mut S) -> usize
where
    for<'a> S::Item<'a>: 'static,
{
    let mut items = Vec::new();
    items.push(source.next());
    items.push(source.next());
    source.restart();
    items.len()
}

/// `held` needs no destruction.
fn copied_field<S: Source>(source: &mut S) -> bool
where
    for<'a> S::Item<'a>: Copy + PartialEq,
{
    let held = Held::<S> {
        item: source.next(),
    };
    let same = held.item == held.item;
    source.restart();
    same
}

#[cfg(copied)]
fn copied<S: Source>(source: &mut S)
where
    for<'a> S::Item<'a>: Copy,
{
    let mut items = Vec::new();
    items.push(source.next());
    source.restart();
}

struct Reader<S>(S);

impl<S: Source> Reader<S> {
    fn skip(&mut self)
    where
        for<'a> S::Item<'a>: Copy,
    {
        let _item = self.0.next();
        self.0.restart();
    }

    /// The clause of `skip` says nothing here.
    #[cfg(sibling)]
    fn advance(&mut self) {
        let _item = self.0.next();
        self.0.restart();
    }
}

#[cfg(ordinary)]
fn ordinary<S: Source>(source: &mut S) {
    let _held = Held::<S> {
        item: source.next(),
    };
    source.restart();
}

fn main() {
    let mut countdown = Countdown {
        left: 5,
        text: String::new(),
    };
    println!("{}", collected(&mut countdown));
    println!("{}", copied_field(&mut countdown));
    let mut reader = Reader(countdown);
    reader.skip();
    println!("{} {}", reader.0.left, reader.0.text);
}
