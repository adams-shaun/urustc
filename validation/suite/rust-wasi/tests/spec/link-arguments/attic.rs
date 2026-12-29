//! An attic whose boxes hold boxes: a search needs more stack than a module
//! usually has.

#![feature(link_arg_attribute)]

#[link(name = "-zstack-size=33554432", kind = "link-arg")]
unsafe extern "C" {}

pub fn rummage(depth: usize) -> usize {
    let things = std::hint::black_box([1u8; 1024]);
    match depth {
        0 => things.len(),
        _ => rummage(depth - 1) + usize::from(things[depth % 1024]),
    }
}
