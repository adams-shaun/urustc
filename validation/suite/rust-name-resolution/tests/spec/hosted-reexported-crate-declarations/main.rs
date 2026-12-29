#![deny(warnings)]
#![allow(unexpected_cfgs)]

extern crate alloc;
pub extern crate alloc as shared;
extern crate core as base;

pub mod names {
    // The declaration is private; what the crate holds is not.
    pub use crate::alloc::string;
    pub use alloc::vec::Vec as List;
    // The crate itself is as public as its root.
    pub use crate::base::{self as root};
    pub use crate::shared as theirs;
    pub(crate) use alloc as ours;
    pub use alloc::{self as whole};

    #[expect(pub_use_of_private_extern_crate)]
    pub use crate::base as expected;
    #[allow(pub_use_of_private_extern_crate)]
    pub use alloc as told;

    #[cfg(by_path)]
    pub use crate::alloc as by_path;
    #[cfg(renamed)]
    pub use crate::base as renamed;
    #[cfg(by_name)]
    pub use alloc as by_name;
}

pub mod inner {
    extern crate alloc as nested;
    #[allow(unused_imports)]
    use self::nested as narrower;
    #[cfg(in_a_module)]
    pub use self::nested as in_a_module;
    // Only the declaration itself is let through, not an import of it.
    #[cfg(through_an_import)]
    pub use self::narrower as through_an_import;

    #[cfg(other_item)]
    mod private {}
    #[cfg(other_item)]
    #[allow(pub_use_of_private_extern_crate)]
    pub use self::private as other_item;

    pub fn text() -> nested::string::String {
        "inner".into()
    }
}

fn main() {
    let list: names::List<u8> = names::whole::vec![1, 2];
    let text: names::string::String = names::told::format!("{list:?}");
    let shared: names::theirs::boxed::Box<u8> = names::ours::boxed::Box::new(3);
    println!("{text} {shared} {}", inner::text());
    println!(
        "{} {}",
        names::root::cmp::max(1, 2),
        names::expected::cmp::min(1, 2)
    );
}
