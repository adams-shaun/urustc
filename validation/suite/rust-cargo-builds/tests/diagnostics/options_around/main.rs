//! The lint levels around an attribute that asks for an option which
//! nothing declares. No configuration but `inside`, `after` and `file`
//! leaves one to report.
#![cfg_attr(surprise, recursion_limit = "256")]
#![deny(unexpected_cfgs)]
#![cfg_attr(not(crate_itself), allow(unexpected_cfgs))]

macro_rules! same {
    ($item:item) => {
        $item
    };
}

macro_rules! chosen {
    ($name:ident) => {
        #[cfg(surprise)]
        fn $name() {}
    };
}

#[deny(unexpected_cfgs)]
mod strict {
    /// A macro gives back the function it was given here.
    #[allow(unexpected_cfgs)]
    pub mod given {
        same! {
            #[cfg(not(surprise))]
            pub fn name() -> &'static str {
                "given"
            }
        }
        chosen!(written);
    }

    /// The attribute belongs to the module, whose own levels come later.
    #[allow(unexpected_cfgs)]
    pub mod outer {
        #[cfg(not(surprise))]
        #[deny(unexpected_cfgs)]
        pub mod inner {
            pub fn name() -> &'static str {
                "inner"
            }
        }
    }
}

/// A file has the levels around its `mod` item.
#[cfg(not(file))]
#[allow(unexpected_cfgs)]
mod apart;

#[cfg(file)]
#[deny(unexpected_cfgs)]
mod apart;

#[cfg(inside)]
#[deny(unexpected_cfgs)]
mod inside {
    same! {
        #[cfg(surprise)]
        fn name() {}
    }
}

#[cfg(after)]
#[deny(unexpected_cfgs)]
mod after {
    #[cfg(surprise)]
    #[allow(unexpected_cfgs)]
    fn name() {}
}

fn main() {
    let names = [strict::given::name(), strict::outer::inner::name()];
    println!("{} {}", names.join(" "), apart::name());
}
