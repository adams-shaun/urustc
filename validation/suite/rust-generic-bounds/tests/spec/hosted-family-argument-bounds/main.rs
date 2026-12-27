// A matrix keeps its elements in the buffer that its allocator picks, and
// the buffer asks for elements that can be cloned. Every written use of
// `Buffer` must prove that. What proves it can be a clause on an
// associated type, or an impl that comes later in the file.

trait Scalar: Clone {}
impl Scalar for u32 {}
impl Scalar for [u32; 2] {}

trait Lanes {
    type Lane;
    fn join(lanes: [Self::Lane; 2]) -> Self;
}

impl Lanes for [u32; 2] {
    type Lane = u32;
    fn join(lanes: [u32; 2]) -> Self {
        lanes
    }
}

trait Allocator<const N: usize> {
    type Buffer<T: Scalar>: AsRef<[T]>;
    fn fill<T: Scalar>(value: impl FnMut(usize) -> T) -> Self::Buffer<T>;
}

struct Inline;

impl<const N: usize> Allocator<N> for Inline {
    type Buffer<T: Scalar> = [T; N];
    fn fill<T: Scalar>(value: impl FnMut(usize) -> T) -> [T; N] {
        std::array::from_fn(value)
    }
}

type Buffer<T, const N: usize> = <Inline as Allocator<N>>::Buffer<T>;

struct Matrix<T, const N: usize, B> {
    buffer: B,
    first: T,
}

type Column<T, const N: usize> = Matrix<T, N, Buffer<T, N>>;

fn column<T: Scalar, const N: usize>(value: impl FnMut(usize) -> T) -> Column<T, N> {
    let buffer = <Inline as Allocator<N>>::fill(value);
    let first = buffer.as_ref()[0].clone();
    Matrix { buffer, first }
}

// `T::Lane: Scalar` is the only thing that proves `T::Lane: Clone` here.
impl<T: Scalar + Lanes, const N: usize> From<[Column<T::Lane, N>; 2]> for Column<T, N>
where
    T::Lane: Scalar,
{
    fn from([low, high]: [Column<T::Lane, N>; 2]) -> Self {
        let (low, high) = (low.buffer.as_ref(), high.buffer.as_ref());
        column(|i| T::join([low[i].clone(), high[i].clone()]))
    }
}

// The same clause for a field and for an associated type.
struct Split<T: Lanes, const N: usize>
where
    T::Lane: Scalar,
{
    low: Buffer<T::Lane, N>,
}

trait Half {
    type Low;
    fn low(self) -> Self::Low;
}

impl<T: Lanes, const N: usize> Half for Split<T, N>
where
    T::Lane: Scalar,
{
    type Low = Buffer<T::Lane, N>;
    fn low(self) -> Self::Low {
        self.low
    }
}

// `Color` meets both bounds, but only the impls below say so.
trait Show<T> {
    fn show(&self, value: &T) -> String;
}

struct Printer;

impl Show<Buffer<Color, 2>> for Printer {
    fn show(&self, [a, b]: &Buffer<Color, 2>) -> String {
        format!("{:06x} {:06x}", a.0, b.0)
    }
}

// The bound holds inside a function pointer's type too, also when an
// argument borrows for the pointer's own lifetime.
struct Visit<T: Lanes>(for<'a> fn(&'a Buffer<T::Lane, 1>, Buffer<Ref<'a, T::Lane>, 1>) -> usize)
where
    T::Lane: Scalar;

#[derive(Clone)]
struct Color(u32);
impl Scalar for Color {}

struct Ref<'a, T>(&'a T);
impl<T> Clone for Ref<'_, T> {
    fn clone(&self) -> Self {
        Ref(self.0)
    }
}
impl<T> Scalar for Ref<'_, T> {}

fn main() {
    let low: Column<u32, 3> = column(|i| i as u32);
    let high: Column<u32, 3> = column(|i| 10 * i as u32 + 5);
    let both = Column::<[u32; 2], 3>::from([low, high]);
    println!("{:?} {:?}", both.first, both.buffer);

    let split = Split::<[u32; 2], 2> { low: [7, 8] };
    println!("{:?}", split.low());

    println!("{}", Printer.show(&[Color(0xff8000), Color(0x20)]));

    let same = Visit::<[u32; 2]>(|kept, [borrowed]| (*borrowed.0 + kept[0]) as usize);
    println!("{}", (same.0)(&[4], [Ref(&38)]));
}
