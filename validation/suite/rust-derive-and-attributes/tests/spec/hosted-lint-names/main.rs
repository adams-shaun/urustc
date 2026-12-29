#![deny(warnings)]
//! The names in lint attributes, on every node that has one.

// A lint that does not exist here is one that a later compiler may have.
#[expect(unknown_lints)]
#[allow(a_lint_of_another_release)]
fn unknown() -> u8 {
    1
}

// The names before it have set its level.
#[allow(unknown_lints, another_lint)]
fn listed() -> u8 {
    2
}

// The former name still sets the level of the lint.
#[allow(renamed_and_removed_lints, static_mut_ref)]
fn renamed() -> u8 {
    static mut COUNT: u8 = 3;
    let count = unsafe { &COUNT };
    *count
}

// Levels for the whole crate mean nothing further in.
#[expect(unused_attributes)]
#[allow(non_ascii_idents)]
fn everywhere() -> u8 {
    4
}

// The lints of tools and of rustdoc are theirs to know.
#[warn(clippy::a_lint, rustdoc::a_lint, rustfmt::a_lint)]
#[cfg_attr(all(), allow(clippy::another))]
struct Tools {
    #[allow(clippy::of_a_field)]
    field: u8,
}

// Nothing reads this list, whatever it holds.
#[cfg(any())]
#[allow({ not a list })]
struct Removed;

#[cfg(unknown)]
#[allow(a_lint_of_another_release)]
struct Unknown;

#[cfg(later)]
#[allow(another_lint, unknown_lints)]
struct Later;

#[cfg(removed)]
#[allow(const_err)]
struct Err;

struct Holder {
    #[cfg_attr(field, allow(tool::lint))]
    value: u8,
}

fn holds(#[cfg_attr(parameter, allow(tool::lint))] holder: &Holder) -> u8 {
    match holder.value {
        #[cfg_attr(arm, allow(tool::lint))]
        5 => 5,
        _ => 0,
    }
}

#[cfg_attr(tool, allow(tool::lint))]
struct Tool;

#[cfg(idle)]
#[rustfmt::skip]
#[cfg_attr(all(),)]
struct Idle;

#[cfg(inner)]
mod inner {
    #![allow(a_lint_of_another_release)]
}

fn main() {
    println!("{} {} {} {}", unknown(), listed(), renamed(), everywhere());
    println!(
        "{} {}",
        holds(&Holder { value: 5 }),
        Tools { field: 6 }.field
    );
    let _ = Tool;
}
