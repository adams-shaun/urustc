//! What a `pub macro` writes itself may be private where the macro is used:
//! paths through private modules, and fields, are seen from the macro's own
//! module. What its caller wrote is seen from the caller's. The type of a
//! function has a privacy too, and the fields that `..` fills in belong to
//! whoever uses the macro.
#![feature(decl_macro)]

mod shapes {
    pub struct Point {
        x: u8,
        y: u8,
    }
    pub struct Wrapped(u8);

    impl Point {
        const FIRST: u8 = 5;
        fn moved(&self) -> u8 {
            self.x + 1
        }
        fn far() -> Point {
            Point { x: 70, y: 2 }
        }
        pub fn sum(&self) -> u8 {
            self.x + self.y
        }
    }

    pub fn point() -> Point {
        Point { x: 3, y: 2 }
    }

    pub macro field($point:expr) { $point.x }
    pub macro made($x:expr) { Point { x: $x, y: 1 } }
    pub macro updated($point:expr) { Point { x: 9, ..$point } }
    pub macro matched($point:expr) { match $point { Point { x, .. } => x } }
    pub macro wrapped($value:expr) { Wrapped($value).0 }
    pub macro moved($point:expr) { $point.moved() }
    pub macro far() { Point::far() }
    pub macro first() { Point::FIRST }
    pub macro offset() { std::mem::offset_of!(Point, x) < size_of::<Point>() }
    pub macro named($point:expr, $field:ident) { $point.$field }
}

mod outer {
    mod inner {
        pub mod deep {
            pub fn length(text: &str) -> usize {
                text.len()
            }
            pub macro wide($text:literal) { concat!("wide ", $text) }
            macro hidden($text:literal) { concat!("hidden ", $text) }
            pub macro from_root($text:literal) { crate::outer::inner::deep::wide!($text) }
            pub macro beside($text:literal) { self::hidden!($text) }
            pub macro above($text:literal) { super::next::other!($text) }
            pub macro call($text:literal) { crate::outer::inner::deep::length($text) }
            pub macro chosen($name:ident, $text:literal) { crate::outer::inner::deep::$name!($text) }
        }
        mod next {
            pub macro other($text:literal) { concat!("other ", $text) }
        }
    }
    pub use self::inner::deep;
}

mod user {
    use crate::outer::deep::*;
    use crate::shapes::*;

    pub fn numbers() -> [u8; 3] {
        [field!(point()), made!(4).sum(), matched!(point())]
    }

    pub fn texts() -> [&'static str; 4] {
        [from_root!("a"), beside!("b"), above!("c"), chosen!(wide, "d")]
    }

    pub fn others() -> (bool, usize) {
        (offset!(), call!("four"))
    }

    #[cfg(NAMED_FIELD)]
    pub fn rejected() -> u8 {
        named!(point(), x)
    }

    #[cfg(NAMED_MACRO)]
    pub fn rejected() -> &'static str {
        chosen!(hidden, "e")
    }

    #[cfg(OWN_FIELD)]
    pub fn rejected() -> u8 {
        point().x
    }

    #[cfg(FILLED_FIELDS)]
    pub fn rejected() -> u8 {
        updated!(point()).sum()
    }

    #[cfg(CONSTRUCTOR)]
    pub fn rejected() -> u8 {
        wrapped!(6)
    }

    #[cfg(METHOD)]
    pub fn rejected() -> u8 {
        moved!(point())
    }

    #[cfg(FUNCTION)]
    pub fn rejected() -> u8 {
        far!().sum()
    }

    #[cfg(CONSTANT)]
    pub fn rejected() -> u8 {
        first!()
    }
}

fn main() {
    println!("{:?}", user::numbers());
    println!("{:?}", user::texts());
    println!("{:?}", user::others());
    #[cfg(any(
        NAMED_FIELD, NAMED_MACRO, OWN_FIELD, FILLED_FIELDS, CONSTRUCTOR, METHOD, FUNCTION, CONSTANT
    ))]
    println!("{:?}", user::rejected());
}
