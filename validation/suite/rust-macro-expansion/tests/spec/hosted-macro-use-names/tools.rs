#[macro_export]
macro_rules! one {
    () => {
        1
    };
}

#[macro_export]
macro_rules! two {
    () => {
        $crate::one!() + 1
    };
}

#[macro_export]
macro_rules! three {
    () => {
        3
    };
}

#[macro_export]
macro_rules! assert_two {
    ($value:expr) => {
        assert_eq!($value, 2)
    };
}

#[allow(unused_macros)]
macro_rules! private {
    () => {};
}

#[allow(unused_macros, unused_imports)]
pub mod inside {
    macro_rules! inner {
        () => {};
    }
    pub use crate::one as one_more;
    pub(crate) use inner;
}
#[allow(unused_imports)]
use inside::inner;
pub use two as second;

pub fn value() -> u8 {
    1
}
