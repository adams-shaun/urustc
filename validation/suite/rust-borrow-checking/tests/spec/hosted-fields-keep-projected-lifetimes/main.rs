// A field may have the type of a projection that names a lifetime. The field
// has the lifetime of its value then, also when the projection is `&'a T`.
struct Map<T>(Vec<T>);

impl<'a, T> IntoIterator for &'a Map<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

struct Iter<'a, T> {
    inner: <&'a Map<T> as IntoIterator>::IntoIter,
}

struct First<'a, T>(<&'a Map<T> as IntoIterator>::Item);

// Derived by hand: `inner` lives as long as the result.
impl<'a, T> Clone for Iter<'a, T> {
    fn clone(&self) -> Self {
        Iter {
            inner: self.inner.clone(),
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.inner.next()
    }
}

#[cfg(not(static_read))]
fn read<'a>(first: First<'a, u8>) -> &'a u8 {
    first.0
}

#[cfg(static_read)]
fn read<'a>(first: First<'a, u8>) -> &'static u8 {
    first.0
}

#[cfg(not(static_write))]
fn write<'a>(byte: &'a u8) -> First<'a, u8> {
    First(byte)
}

#[cfg(static_write)]
fn write<'a>(byte: &'a u8) -> First<'static, u8> {
    First(byte)
}

#[cfg(static_pattern)]
fn taken<'a>(first: First<'a, u8>) -> &'static u8 {
    let First(byte) = first;
    byte
}

fn needs<'a, T: 'a>(_: T) -> &'static str {
    "outlives"
}

// The field is a `&'a T`, so the type itself implies `T: 'a`.
fn implied<'a, T>(_: First<'a, T>, value: T) -> &'static str {
    needs::<'a, T>(value)
}

#[cfg(not_implied)]
fn unrelated<'a, T>(_: First<'a, u8>, value: T) -> &'static str {
    needs::<'a, T>(value)
}

fn main() {
    let map = Map(vec![1u8, 2, 3]);
    let mut iter = Iter {
        inner: (&map).into_iter(),
    };
    let copy = iter.clone();
    let first = iter.next();
    println!("{first:?} {:?}", copy.collect::<Vec<_>>());
    println!("{} {}", read(First(&map.0[1])), write(&map.0[2]).0);
    println!("{}", implied(First(&map.0[0]), 9u8));
}
