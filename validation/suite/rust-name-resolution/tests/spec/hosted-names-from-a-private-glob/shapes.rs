#![crate_type = "lib"]
pub const SIDES: usize = 4;
pub struct Square(pub u32);
pub fn area(square: &Square) -> u32 {
    square.0 * square.0
}
