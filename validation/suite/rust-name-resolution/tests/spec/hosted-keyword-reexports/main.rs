//! `self` and `super` name a module as its `mod` item declares it. A `use` of
//! one cannot make it more visible than that item does.
#![allow(unused_imports)]

pub fn name() -> &'static str {
    "root"
}

pub mod open {
    pub fn name() -> &'static str {
        "open"
    }

    /// The parent is the crate's root, which everyone may name.
    pub use super as parent;

    pub mod deep {
        pub use self as me;
        pub use self::super as parent;
        pub use super::super::{self as top};
        pub use super::{self as again};
        pub use crate as root;

        pub fn name() -> &'static str {
            "deep"
        }
    }

    mod hidden {
        /// As visible as `hidden` itself.
        pub(super) use self as me;
        /// The parent is public, though this module is not.
        pub use super as parent;

        #[cfg(OWN_MODULE)]
        pub use self as shown;
        #[cfg(OWN_IN_CRATE)]
        pub(crate) use self as shown;

        pub fn name() -> &'static str {
            "hidden"
        }

        pub mod inner {
            pub(in crate::open) use super as parent;
            pub use super::super as grandparent;

            #[cfg(PARENT_IN_PRIVATE)]
            pub use super as shown;
            #[cfg(PARENT_IN_CRATE)]
            pub(crate) use super as shown;
        }
    }

    pub fn names() -> [&'static str; 4] {
        [
            hidden::me::name(),
            hidden::parent::name(),
            hidden::inner::parent::name(),
            hidden::inner::grandparent::name(),
        ]
    }
}

mod shut {
    pub fn name() -> &'static str {
        "shut"
    }

    pub mod inner {
        pub(crate) use super as parent;
        pub(crate) use super::{self as again};

        #[cfg(SUPER_AFTER_SELF)]
        pub use self::super as shown;
        #[cfg(GROUPED_SUPER)]
        pub use self::super as shown;
        #[cfg(SUPER_OF_CRATE)]
        pub use super as shown;
        #[cfg(SUPER_IN_GROUP)]
        pub use super::{self as shown};
        #[cfg(BY_NAME)]
        pub use crate::shut as shown;
    }
}

fn main() {
    use open::deep;
    println!("{} {}", open::parent::name(), deep::me::name());
    println!("{} {}", deep::parent::name(), deep::again::name());
    println!("{} {}", deep::top::name(), deep::root::name());
    println!("{:?}", open::names());
    println!(
        "{} {}",
        shut::inner::parent::name(),
        shut::inner::again::name()
    );
}
