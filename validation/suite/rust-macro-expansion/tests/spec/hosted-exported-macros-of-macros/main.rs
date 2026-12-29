#![deny(warnings)]
#![allow(unexpected_cfgs)]

macro_rules! define {
    ($($name:ident = $value:literal;)*) => {
        $(
            #[macro_export]
            macro_rules! $name {
                () => {
                    $value
                };
            }
        )*
    };
}

mod tables {
    define! {
        first = "a";
        second = "b";
    }

    // A name without a path is found in textual scope.
    pub const BOTH: &str = concat!(first!(), second!());
}

#[macro_export]
macro_rules! written {
    () => {
        "w"
    };
}

#[macro_export]
macro_rules! through {
    () => {
        $crate::written!()
    };
}

macro_rules! define_third {
    ($text:literal) => {
        #[macro_export]
        macro_rules! _third {
            () => {
                $text
            };
        }
    };
}
define_third!("c");

// An import has a place that paths can wait for.
#[doc(inline)]
pub use _third as third;

mod renamed {
    pub use crate::third as other;

    pub const TEXT: &str = concat!(crate::third!(), other!(), crate::renamed::other!());
}

mod users {
    // Neither a glob nor the scopes around are a path to the macro.
    use crate::written as own;
    use crate::*;

    pub const TEXT: &str = concat!(first!(), own!(), crate::written!(), through!());

    #[cfg(allowed_here)]
    #[allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]
    pub const ALLOWED: &str = crate::first!();
}

#[cfg(by_import)]
mod importing {
    use crate::second as imported;

    pub const TEXT: &str = imported!();
}

#[cfg(by_dollar_crate)]
macro_rules! dollar_crate {
    () => {
        $crate::first!()
    };
}

fn main() {
    #[cfg(by_path)]
    println!("{}", crate::first!());
    #[cfg(by_import)]
    println!("{}", importing::TEXT);
    #[cfg(by_self)]
    println!("{}", self::first!());
    #[cfg(by_dollar_crate)]
    println!("{}", dollar_crate!());
    println!("{} {} {}", tables::BOTH, users::TEXT, first!());
    println!("{}", renamed::TEXT);
}
