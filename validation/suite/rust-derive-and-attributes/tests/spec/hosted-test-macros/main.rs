#![feature(test, custom_test_frameworks, cfg_eval)]
#![deny(warnings)]
//! The attribute macros of the standard prelude for tests: outside a test
//! build their functions are gone, and rustc only lints their form.

// Nothing in a removed function is resolved.
#[bench]
fn removed(_: &mut missing::Bencher) -> missing::Type {
    missing!()
}

#[test_case]
const REMOVED: missing::Type = missing::VALUE;

#[test_case]
fn case() {
    missing()
}

mod inner {
    #[core::prelude::v1::bench]
    fn removed() {}

    #[expect(duplicate_macro_attributes)]
    pub mod twice {
        #[bench]
        #[bench]
        fn removed() {}
    }
}

// It configures the item and nothing else.
#[cfg_eval]
struct Kept {
    #[cfg(any())]
    missing: missing::Type,
    value: u8,
}

#[cfg_eval]
fn kept() -> Kept {
    Kept {
        #[cfg(any())]
        missing: 1,
        value: 2,
    }
}

#[cfg(structure)]
#[bench]
struct Structure;

struct Holder;

impl Holder {
    #[cfg_attr(method, bench)]
    fn value(&self) -> u8 {
        3
    }
}

#[cfg(bench_word)]
#[bench(name)]
fn word() {}

#[cfg(cases_word)]
#[test_case = "name"]
fn word() {}

#[cfg(both)]
#[test]
#[test]
fn twice() {}

fn main() {
    println!("{} {}", kept().value, Holder.value());
}
