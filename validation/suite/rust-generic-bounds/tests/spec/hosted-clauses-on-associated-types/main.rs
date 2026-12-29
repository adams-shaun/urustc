//! A trait's clause on one of its own associated types is a bound of that
//! type, which each use of the trait may assume. One on another trait's, or
//! for other arguments of the trait, is asked of the use.

trait Shape {
    type Unit;

    fn unit(&self) -> Self::Unit;
}

// `Self::Part` is `Solid`'s own, and so is what is projected from it.
trait Solid: Shape
where
    Self::Part: Shape,
    <Self::Part as Shape>::Unit: Copy + PartialEq,
{
    type Part;

    fn part(&self) -> Self::Part;
}

fn same_unit<S: Solid>(solid: &S) -> bool {
    let unit = solid.part().unit();
    let copy = unit;
    unit == copy
}

struct Side(u8);

impl Shape for Side {
    #[cfg(not(impl_))]
    type Unit = u8;
    #[cfg(impl_)]
    type Unit = String;

    #[cfg(not(impl_))]
    fn unit(&self) -> u8 {
        self.0
    }

    #[cfg(impl_)]
    fn unit(&self) -> String {
        self.0.to_string()
    }
}

struct Cube(u8);

impl Shape for Cube {
    type Unit = String;

    fn unit(&self) -> String {
        format!("{}^3", self.0)
    }
}

impl Solid for Cube {
    type Part = Side;

    fn part(&self) -> Side {
        Side(self.0)
    }
}

// `Unit` is `Shape`'s: whoever names `Named` has to show the clause.
trait Named: Shape
where
    <Self as Shape>::Unit: PartialEq,
{
    type Name;

    fn is_unit(&self, unit: Self::Unit) -> bool {
        self.unit() == unit
    }
}

impl Named for Cube {
    type Name = ();
}

#[cfg(not(supertrait))]
fn has_unit<N: Named>(named: &N, unit: N::Unit) -> bool
where
    N::Unit: PartialEq,
{
    named.is_unit(unit)
}

#[cfg(supertrait)]
fn has_unit<N: Named>(named: &N, unit: N::Unit) -> bool {
    named.is_unit(unit)
}

// As a constraint of the supertrait the bound is assumed.
trait Copied: Shape<Unit: Copy> {
    type Pair;
}

impl Copied for Side {
    type Pair = [u8; 2];
}

fn twice<C: Copied>(shape: &C) -> [C::Unit; 2] {
    let unit = shape.unit();
    [unit, unit]
}

#[cfg(every_lifetime)]
trait Lend<'a>
where
    for<'b> <Self as Lend<'b>>::Item: Clone,
{
    type Item;
}

#[cfg(every_lifetime)]
fn cloned<'a, L: Lend<'a>>(item: &<L as Lend<'a>>::Item) -> <L as Lend<'a>>::Item {
    item.clone()
}

#[cfg(swapped)]
trait Between<'a, 'b>
where
    <Self as Between<'b, 'a>>::Item: Clone,
{
    type Item;
}

#[cfg(swapped)]
fn between<'a, 'b, L: Between<'a, 'b>>(item: &<L as Between<'a, 'b>>::Item) {
    let _ = item.clone();
}

fn main() {
    println!(
        "{} {}",
        same_unit(&Cube(3)),
        has_unit(&Cube(2), "2^3".to_string())
    );
    println!(
        "{:?} {}",
        twice(&Side(4)),
        size_of::<<Side as Copied>::Pair>()
    );
    println!("{}", size_of::<<Cube as Named>::Name>());
}
