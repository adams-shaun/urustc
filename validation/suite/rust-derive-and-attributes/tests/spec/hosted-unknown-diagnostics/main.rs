#![deny(warnings)]
//! rustc knows a few names in `diagnostic::`. Any other is a warning wherever
//! an attribute may stand, at the levels there.

struct Shape(u8);

#[expect(unknown_diagnostic_attributes)]
#[diagnostic::sketch]
impl Shape {
    fn sides(&self) -> u8 {
        self.0
    }
}

// The older name of the lint and of three others is a group.
#[expect(unknown_or_malformed_diagnostic_attributes)]
#[diagnostic::sketch(of = "this", and, that)]
impl Clone for Shape {
    fn clone(&self) -> Shape {
        Shape(self.0)
    }
}

#[allow(unknown_diagnostic_attributes)]
fn area(#[diagnostic::unit] side: u8) -> u8 {
    #[diagnostic::step]
    let square = side * side;
    square
}

#[expect(unknown_diagnostic_attributes)]
enum Size {
    #[diagnostic::least]
    Small,
}

macro_rules! declare {
    ($name:ident) => {
        #[expect(unknown_diagnostic_attributes)]
        #[diagnostic::made]
        mod $name {
            pub const VALUE: u8 = 5;
        }
    };
}

declare!(made);

#[cfg(any())]
#[diagnostic::gone]
mod gone {}

#[cfg(on_impl)]
#[diagnostic::sketch]
impl Drop for Shape {
    fn drop(&mut self) {}
}

#[cfg(misspelled)]
#[diagnostic::do_not_recomend]
impl Default for Shape {
    fn default() -> Shape {
        Shape(0)
    }
}

#[cfg(both_names)]
#[expect(malformed_diagnostic_attributes)]
#[diagnostic::sketch]
impl Copy for Shape {}

fn main() {
    let shape = Shape(4);
    println!("{} {}", shape.clone().sides(), area(3));
    println!("{} {}", made::VALUE, Size::Small as u8);
}
