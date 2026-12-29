#![deny(warnings)]
#![allow(unexpected_cfgs)]
#![cfg_attr(not(denied), allow(ambiguous_glob_imports))]

mod by_import {
    pub use shapes::Unit;
    pub use shapes::area;
    pub use shapes::inner::name as inner_name;
}

mod by_glob {
    use again::*;

    // The first glob's definitions, as if there were no other.
    pub fn all() -> (u32, Unit, &'static str) {
        (area(3), 2, label!())
    }

    pub fn width() -> usize {
        size_of::<Unit>()
    }

    // In a pattern, such a name is no constant.
    #[allow(non_snake_case)]
    pub fn limit(value: u32) -> u32 {
        match value {
            LIMIT => LIMIT + 1,
        }
    }
}

// The crate's own item is not disputed, nor is what one glob gives.
mod shadowed {
    #![deny(ambiguous_glob_imports)]
    use shapes::*;

    fn area(side: u32) -> u32 {
        side
    }

    pub fn sides() -> (u32, u32) {
        (area(7), sides_of_first())
    }
}

#[cfg(any(among_own_globs, own_pattern))]
mod own {
    mod one {
        pub fn value() {}
    }
    mod two {
        pub fn value() {}
    }
    #[allow(unused_imports)]
    use one::*;
    #[allow(unused_imports)]
    use two::*;

    pub fn give() {
        #[cfg(among_own_globs)]
        value();
        #[cfg(own_pattern)]
        let value = 1;
        #[cfg(own_pattern)]
        let _ = value;
    }
}

fn main() {
    #[cfg(any(among_own_globs, own_pattern))]
    own::give();
    let unit: by_import::Unit = 1;
    println!(
        "{} {}",
        by_import::area(unit.into()),
        by_import::inner_name()
    );
    println!(
        "{:?} {} {}",
        by_glob::all(),
        by_glob::width(),
        by_glob::limit(8)
    );
    println!("{:?}", shadowed::sides());
}
