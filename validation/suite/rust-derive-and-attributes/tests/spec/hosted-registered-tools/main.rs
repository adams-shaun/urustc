#![deny(warnings)]
#![feature(register_tool)]
#![register_tool(checker, outliner)]
#![register_attribute_tool(marker)]
#![register_lint_tool(marker)]
#![cfg_attr(twice, register_tool(checker))]
#![cfg_attr(both_kinds, register_lint_tool(outliner))]
#![cfg_attr(reserved, register_tool(rustc))]
#![cfg_attr(no_word, register_tool(checker::part))]
#![cfg_attr(weakened, forbid(duplicate_tools))]
#![allow(unexpected_cfgs)]
#![allow(checker::a_lint, marker::another)]

#[checker::noted]
#[outliner::skip(1, 2)]
#[marker::here = "x"]
fn noted() -> u8 {
    1
}

#[cfg_attr(weakened, allow(duplicate_tools))]
fn main() {
    println!("{}", noted());
}
