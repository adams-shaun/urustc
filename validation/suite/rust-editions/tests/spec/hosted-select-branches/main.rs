//! `cfg_select!` takes the first branch whose predicate holds. A branch
//! that no configuration reaches is reported by
//! `unreachable_cfg_select_predicates`, in the group `unused`: one after
//! `_` or `true`, one that asks for an option again, and one after an
//! option and its negation. Combinations and values are passed over.
//! `any(unix, windows)` from an `expr` fragment is a predicate too.

#![deny(unused)]
#![allow(unexpected_cfgs)]

cfg_select! {
    first => { fn chosen() -> &'static str { "first" } }
    not(second) => { fn chosen() -> &'static str { "not second" } }
    any(first, second) => { fn chosen() -> &'static str { "either" } }
    all(first, second) => { fn chosen() -> &'static str { "both" } }
    feature = "x" => { fn chosen() -> &'static str { "x" } }
    feature = "x" => { fn chosen() -> &'static str { "x again" } }
    _ => { fn chosen() -> &'static str { "none" } }
}

macro_rules! select {
    ($predicate:expr) => {
        cfg_select! {
            $predicate => { 1 }
            _ => { 0 }
        }
    };
}

#[cfg(after_wildcard)]
cfg_select! {
    _ => {}
    first => {}
}

#[cfg(asked_again)]
cfg_select! {
    first => {}
    r#first => {}
    _ => {}
}

#[cfg(both_ways)]
cfg_select! {
    not(first) => {}
    first => {}
    second => {}
}

#[cfg(not_a_predicate)]
const NONE: u8 = select!((first));

fn main() {
    let wide = select!(any(first, target_pointer_width = "64"));
    println!("{} {} {}", chosen(), wide, select!(all(first, not(second))));

    #[allow(unreachable_cfg_select_predicates)]
    {
        println!("{}", cfg_select! { true => { "yes" } false => { "no" } });
    }
}
