// `&mut Wrapper<T>` is an iterator source where `&mut T` is one. The impl of
// the library for every iterator says nothing of `&mut Wrapper<T>`, which is
// no iterator, but a second impl for the same type is an error.
struct Wrapper<T> {
    inner: T,
}

impl<'a, T> IntoIterator for &'a Wrapper<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        (&self.inner).into_iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Wrapper<T>
where
    &'a mut T: IntoIterator,
{
    type Item = <&'a mut T as IntoIterator>::Item;
    type IntoIter = <&'a mut T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        (&mut self.inner).into_iter()
    }
}

#[cfg(overlapping)]
impl<'a> IntoIterator for &'a mut Wrapper<Vec<u8>> {
    type Item = u8;
    type IntoIter = std::vec::IntoIter<u8>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.clone().into_iter()
    }
}

fn main() {
    let mut numbers = Wrapper {
        inner: vec![1, 2, 3],
    };
    for n in &mut numbers {
        *n *= 10;
    }
    for n in &numbers {
        print!("{n} ");
    }
    println!();
}
