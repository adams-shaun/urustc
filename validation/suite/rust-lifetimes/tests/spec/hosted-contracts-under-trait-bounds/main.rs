// An implementation's method may rely on what the bounds of its parameters
// imply: `N: Field` says `N: 'static` where `trait Field: 'static`. The trait
// method's signature names the implementation's own associated types, which
// need `Cell<N>: 'static`.

trait Field: Copy + 'static {
    type Real: Field;
    fn from_real(re: Self::Real) -> Self;
    fn double(self) -> Self;
}

impl Field for i32 {
    type Real = i32;
    fn from_real(re: i32) -> i32 {
        re
    }
    fn double(self) -> i32 {
        self * 2
    }
}

#[derive(Clone, Copy, Debug)]
struct Cell<N>(N, N);

impl<N: Field> Field for Cell<N> {
    type Real = N::Real;
    fn from_real(re: Self::Real) -> Self {
        Cell(N::from_real(re), N::from_real(re).double())
    }
    fn double(self) -> Self {
        Cell(self.0.double(), self.1.double())
    }
}

// A bound by a lifetime of the implementation.
trait Within<'x>: 'x {
    type Part;
    fn part(&self, or: Self::Part) -> Self::Part;
}

trait Lives<'x>: 'x {}
impl<'x> Lives<'x> for &'x str {}

impl<'x, 'y: 'x, N: Lives<'y> + Copy> Within<'x> for Cell<N> {
    type Part = N;
    fn part(&self, _: Self::Part) -> Self::Part {
        self.1
    }
}

// A clause that the trait's method does not state follows as well.
trait Named {
    fn name(&self) -> &'static str;
}

impl<N: Field> Named for Cell<N> {
    fn name(&self) -> &'static str
    where
        N: 'static,
    {
        "cell"
    }
}

#[cfg(no_bound)]
impl<N: Clone> Named for Vec<N> {
    fn name(&self) -> &'static str
    where
        N: 'static,
    {
        "many"
    }
}

#[cfg(a_shorter_bound)]
impl<'x, N: Lives<'x>> Named for Option<N> {
    fn name(&self) -> &'static str
    where
        N: 'static,
    {
        "maybe"
    }
}

#[cfg(a_projection)]
impl<'x, 'y, N: Lives<'y> + Copy> Within<'x> for [N; 1] {
    type Part = u8;
    fn part(&self, or: Self::Part) -> Self::Part {
        or
    }
}

fn main() {
    let cell = Cell::<Cell<i32>>::from_real(3);
    println!("{:?} {:?}", cell, cell.double());
    let text = String::from("b");
    println!("{} {}", Cell("a", &text[..]).part("c"), cell.name());
}
