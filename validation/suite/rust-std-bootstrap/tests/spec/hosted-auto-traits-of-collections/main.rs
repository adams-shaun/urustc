// The tables of a `HashMap` hold a `NonNull`, whose pointer has a type with a
// restricted range. It is `Unpin` as the pointer is, so that an impl for
// `T: Unpin` applies to a map.
use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Write};
#[cfg(pinned)]
use std::marker::PhantomPinned;
use std::pin::Pin;

struct Sink<'a, T>(Pin<&'a mut T>, usize);

impl<T: Unpin + Extend<(usize, char)>> Write for Sink<'_, T> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            self.0.as_mut().get_mut().extend([(self.1, c)]);
            self.1 += 1;
        }
        Ok(())
    }
}

#[cfg(pinned)]
#[derive(Default)]
struct Fixed(PhantomPinned);

#[cfg(pinned)]
impl Extend<(usize, char)> for Fixed {
    fn extend<I: IntoIterator<Item = (usize, char)>>(&mut self, _: I) {}
}

fn fill<T: Unpin + Extend<(usize, char)> + Default>() -> T {
    let mut target = T::default();
    write!(Sink(Pin::new(&mut target), 0), "{}{}", 12, 'x').unwrap();
    target
}

fn main() {
    let map: HashMap<usize, char> = fill();
    let mut found: Vec<_> = map.into_iter().collect();
    found.sort();
    println!("{found:?}");
    println!("{:?}", fill::<BTreeMap<usize, char>>());
    #[cfg(pinned)]
    fill::<Fixed>();
}
