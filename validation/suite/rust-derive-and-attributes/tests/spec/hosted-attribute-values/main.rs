#![doc = title!()]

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
    let _ = (Written, Joined, Passed, Called);
    println!("{}", inner::three());
}
