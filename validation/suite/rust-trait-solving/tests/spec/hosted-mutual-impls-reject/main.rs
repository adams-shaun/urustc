//! Each implementation asks for the other one, so neither ever holds. With
//! an argument that nothing decides, every turn asks the same question
//! about a new variable.

trait Reach<Place> {}

struct Harbor;
struct Island;

impl<Place> Reach<Place> for Harbor
where
    Harbor: Reach<Place>,
    Island: Reach<Place>,
{
}

impl<Place> Reach<Place> for Island where Harbor: Reach<Place> {}

fn travel<From: Reach<Place>, Place>() {}

fn main() {
    travel::<Harbor, _>();
}
