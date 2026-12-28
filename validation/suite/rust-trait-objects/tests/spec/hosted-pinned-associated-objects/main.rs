//! Smart pointers to the value of an associated type, such as the
//! `Pin<&mut <P as Deref>::Target>` of `Pin::as_mut`, coerce to an object
//! once the associated type is known.

use std::cell::Cell;
use std::fmt::Debug;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::rc::Rc;

/// A source of numbers.
trait Source {
    fn next(self: Pin<&mut Self>) -> Option<u32>;
    fn left(&self) -> usize;
}

/// Another trait, which nothing here implements.
#[cfg(other_trait)]
trait Other {}

/// Counts down to zero, and says so when it is dropped.
struct Down(u32);

impl Source for Down {
    fn next(mut self: Pin<&mut Self>) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }

    fn left(&self) -> usize {
        self.0 as usize
    }
}

impl Drop for Down {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Holds a boxed source, and lends it without its markers.
struct Body {
    inner: Option<Pin<Box<dyn Source + Send + Sync>>>,
}

impl Body {
    fn new(source: impl Source + Send + Sync + 'static) -> Body {
        Body {
            inner: Some(Box::pin(source)),
        }
    }

    #[cfg(not(any(marker, lengthened, other_trait)))]
    fn source(&mut self) -> Option<Pin<&mut dyn Source>> {
        self.inner
            .as_mut()
            .map(|inner| -> Pin<&mut dyn Source> { inner.as_mut() })
    }

    #[cfg(other_trait)]
    fn source(&mut self) -> Option<Pin<&mut dyn Other>> {
        Some(self.inner.as_mut()?.as_mut())
    }

    #[cfg(marker)]
    fn source(&mut self) -> Option<Pin<&mut (dyn Source + Unpin)>> {
        Some(self.inner.as_mut()?.as_mut())
    }

    #[cfg(lengthened)]
    fn source(&mut self) -> Option<Pin<&'static mut dyn Source>> {
        Some(self.inner.as_mut()?.as_mut())
    }

    fn shared(&self) -> Pin<&dyn Source> {
        self.inner.as_ref().expect("a source").as_ref()
    }
}

/// A pointer that lends its target in several wrappers.
struct Lender<P>(P);

impl<P: Deref> Lender<P> {
    fn cell(&self) -> Cell<&P::Target> {
        Cell::new(&*self.0)
    }

    fn boxed(&self) -> Box<P::Target>
    where
        P::Target: Clone,
    {
        Box::new((*self.0).clone())
    }
}

/// Lends a value whose size is known only through the clause.
fn erased<'a, P: DerefMut>(value: &'a mut Pin<P>) -> Pin<&'a mut dyn Source>
where
    P::Target: Source,
    P::Target: Sized,
{
    value.as_mut()
}

/// The same value without the clause may be a slice or an object.
#[cfg(open_size)]
fn unsized_target<'a, P: DerefMut>(value: &'a mut Pin<P>) -> Pin<&'a mut dyn Source>
where
    P::Target: Source,
{
    value.as_mut()
}

/// Either of two sources. The first one holds no borrow, the second may.
fn either<'a>(
    first: bool,
    a: &'a mut Pin<Box<dyn Source + Send>>,
    b: Pin<&'a mut (dyn Source + 'a)>,
) -> Pin<&'a mut (dyn Source + 'a)> {
    if first { a.as_mut() } else { b }
}

#[cfg(outlives)]
fn both<'a>(
    first: bool,
    a: &'a mut Pin<Box<dyn Source + Send>>,
    b: Pin<&'a mut (dyn Source + 'a)>,
) -> Pin<&'a mut (dyn Source + 'static)> {
    if first { a.as_mut() } else { b }
}

fn main() {
    let mut body = Body::new(Down(3));
    while let Some(n) = body.source().and_then(|source| source.next()) {
        println!("{n} {}", body.shared().left());
    }
    println!("{}", Body { inner: None }.source().is_none());

    let text = Lender(Rc::new(String::from("text")));
    let shown: Cell<&dyn Debug> = text.cell();
    println!("{:?}", shown.get());
    let copied: Box<dyn Debug> = text.boxed();
    println!("{copied:?}");
    let array = Lender(Box::new([1u8, 2, 3]));
    let bytes: Box<[u8]> = array.boxed();
    println!("{bytes:?} {}", bytes.len());

    let mut pinned = Box::pin(Down(9));
    println!("{:?}", erased(&mut pinned).next());

    let mut a: Pin<Box<dyn Source + Send>> = Box::pin(Down(5));
    println!("{:?}", either(true, &mut a, pinned.as_mut()).next());
    println!("{:?}", either(false, &mut a, pinned.as_mut()).next());
    println!("{} {}", a.left(), pinned.left());
}
