//! `f16` and `f32` both convert to `f32`, so a conversion does not say
//! which of them the literal is. Then it is an `f32`, not an `f64`.
#![expect(float_literal_f32_fallback)]

fn scale(factor: impl Into<f32>) -> f32 {
    factor.into() * 3.0
}

fn widen(value: impl Into<f64>) -> f64 {
    value.into()
}

struct Point(f32, f32);

impl<A: Into<f32>, B: Into<f32>> From<(A, B)> for Point {
    fn from((x, y): (A, B)) -> Point {
        Point(x.into(), y.into())
    }
}

fn main() {
    println!("{} {}", scale(0.1), scale(-2.5));

    // The literal is decided once for all its uses.
    let step = 0.2;
    println!("{} {}", scale(step), size_of_val(&step));

    let Point(x, y) = (1.1, 2).into_point();
    println!("{x} {y}");
    println!("{:?}", [0.3, 0.7].map(scale));

    // `f64` is one of several here too, and the ordinary default.
    println!("{}", widen(0.1));
    println!("{}", scale(0.1f32) == scale(0.1));
}

trait IntoPoint {
    fn into_point(self) -> Point;
}

impl<A: Into<f32>> IntoPoint for (A, u8) {
    fn into_point(self) -> Point {
        Point::from((self.0, self.1))
    }
}
