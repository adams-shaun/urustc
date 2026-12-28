//! A file can be two modules, each with its own items. A file can also
//! remove the module it would be.

#[path = "shape.rs"]
mod circle;
#[path = "shape.rs"]
mod square;

mod platform;
mod platform {
    pub const NAME: &str = "any platform";
}

use circle::Describe as _;
use square::Describe as _;

fn main() {
    let small = circle::Shape::new(2);
    let large = square::Shape::new(9);
    println!("{} {}", small.describe(), large.describe());
    assert_eq!(small.clone(), small);
    assert_ne!(large, square::Shape::default());

    // One counts nothing for the other.
    circle::count();
    circle::count();
    println!("{} {}", circle::count(), square::count());
    println!("{}", platform::NAME);
}
