// The buffer asks for elements that can be cloned. `T: Clone` says nothing
// about `T::Lane`, so this header does not prove what `Buffer<T::Lane>`
// requires.

trait Lanes {
    type Lane;
}

impl Lanes for [String; 2] {
    type Lane = String;
}

trait Allocator {
    type Buffer<T: Clone>;
}

struct Heap;

impl Allocator for Heap {
    type Buffer<T: Clone> = Vec<T>;
}

struct Matrix<T>(<Heap as Allocator>::Buffer<T>)
where
    T: Clone;

impl<T: Clone + Lanes> From<<Heap as Allocator>::Buffer<T::Lane>> for Matrix<T> {
    fn from(_: <Heap as Allocator>::Buffer<T::Lane>) -> Self {
        Matrix(Vec::new())
    }
}

fn main() {
    println!(
        "{}",
        Matrix::<[String; 2]>::from(vec![String::new()]).0.len()
    );
}
