//! A clause can size a type that never is, as `where [T]: Sized` does. No
//! call can meet it, but the body is checked with it: a pointer to such a
//! type is thin there, for each cast.

pub trait Reads<T> {
    fn read(&self) -> T;
}

pub struct Tail<T: ?Sized> {
    _head: u8,
    _tail: T,
}

/// The clause names a lifetime, so it is not found to be wrong here.
pub fn address<'a>(view: *const [&'a u8]) -> usize
where
    [&'a u8]: Sized,
{
    view as usize
}

pub fn of_an_address<'a>(at: usize, byte: *const u8) -> [*const [&'a u8]; 2]
where
    [&'a u8]: Sized,
{
    [at as *const [&'a u8], byte as *const [&'a u8]]
}

/// The trait has other arguments, so the pointer can't keep its vtable.
pub fn reads_other<'a>(from: *const (dyn Reads<u16> + 'a)) -> *const (dyn Reads<u8> + 'a)
where
    dyn Reads<u8> + 'a: Sized,
{
    from as *const (dyn Reads<u8> + 'a)
}

/// The end of a struct is what decides the pointer.
pub fn ending<'a>(from: *const Tail<dyn Reads<u8> + 'a>) -> usize
where
    dyn Reads<u8> + 'a: Sized,
{
    from as usize
}

/// `Copy` requires `Sized`.
pub fn copied<T>(one: *const T, all: *const [T]) -> [*const [T]; 3]
where
    [T]: Copy,
{
    [one as *const [T], all, all as *const T as *const [T]]
}

#[cfg(shorter)]
pub fn shorter<T>(all: *const [T]) -> *const [u8]
where
    [T]: Sized,
{
    all as *const [u8]
}

#[cfg(text)]
pub fn text<'a>(all: *const [&'a u8]) -> *const str
where
    [&'a u8]: Sized,
{
    all as *const str
}

#[cfg(widened)]
pub fn widened<'a>(from: *const (dyn Reads<u8> + 'a)) -> *const (dyn Reads<u16> + 'a)
where
    dyn Reads<u8> + 'a: Sized,
{
    from as *const (dyn Reads<u16> + 'a)
}

struct Seven;

impl Reads<u8> for Seven {
    fn read(&self) -> u8 {
        7
    }
}

fn main() {
    let object: *const dyn Reads<u8> = &Seven;
    let same = object as *const Seven as usize == object.cast::<u8>() as usize;
    println!("{same} {}", unsafe { &*object }.read());
    let all = [1u16, 2, 3];
    let view: *const [u16] = &all;
    println!("{}", (view as *const [u8]).len());
}
