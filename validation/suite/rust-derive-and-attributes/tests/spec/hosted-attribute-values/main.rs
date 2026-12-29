#![doc = title!()]
#![deny(warnings)]
#![allow(unexpected_cfgs)]

macro_rules! title {
    () => {
        "A crate that names its own title"
    };
}
use title;

#[doc = summary!()]
mod inner {
    #![doc = summary!()]

    macro_rules! summary {
        () => {
            "resolved where the module's items are"
        };
    }
    use summary;

    pub fn three() -> u32 {
        3
    }
}

macro_rules! documented {
    ($text:expr, $name:ident) => {
        #[doc = $text]
        pub struct $name;
    };
}

macro_rules! passed {
    ($text:expr, $name:ident) => {
        documented!($text, $name);
    };
}

documented!("written", Written);
documented!(concat!("two ", "parts"), Joined);
passed!("passed on", Passed);

// Nobody reads these, but their names and pieces are the program's.
macro_rules! sized {
    ($name:ident, $bits:literal, $least:literal) => {
        #[doc = concat!("`", stringify!($name), "` has ", $bits, " bits, from ", $least, ".",)]
        #[doc = stringify!($name [$bits])]
        #[doc = concat!()]
        // An option makes the compiler look at all of them.
        #[doc(alias = "size")]
        pub struct $name;
    };
}
sized!(Byte, 8, -128);

mod own {
    macro_rules! concat {
        ($text:literal) => {
            $text
        };
        ($text:literal, two) => {
            1 + 1
        };
    }
    #[doc = concat!("by the macro above")]
    pub struct One;
    #[cfg(shadowed)]
    #[doc = concat!("x", two)]
    pub struct Two;
    #[cfg(unmatched)]
    #[doc = concat!("x", "y")]
    pub struct Two;
}

#[cfg(bytes)]
#[doc = concat!("a", b"b")]
struct Bytes;
#[cfg(joined)]
#[doc = concat!("a" "b")]
struct Joint;
#[cfg(nested)]
#[doc = concat!("a", missing!())]
struct Nested;
#[cfg(suffixed)]
#[doc = concat!("a"suffix)]
struct Suffixed;

#[cfg(later)]
#[doc = summary!()]
mod without {}
#[cfg(sum)]
documented!("a" + stringify!(b), Sum);
#[cfg(name)]
#[doc = text]
struct Name;
#[cfg(number)]
#[doc = -1]
struct Number;
#[cfg(tool)]
#[rustfmt::skip = text]
struct Tool;
#[cfg(ignored)]
#[ignore = text]
fn ignored() {}
#[cfg_attr(called, doc = missing!())]
struct Called;

fn main() {
    let _ = (Written, Joined, Passed, Called, Byte, own::One);
    println!("{}", inner::three());
}
