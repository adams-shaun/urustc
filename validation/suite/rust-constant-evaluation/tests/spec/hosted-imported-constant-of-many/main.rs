//! The initializer of a constant of another crate is not in this one, also when the evaluation needs many
//! constants one after another.

use parts::{List, Lists};

const HERE: Lists = Lists::ALL;
const SUM: u32 = {
    let lists = Lists::ALL;
    let sum = lists.sum();
    std::mem::forget(lists);
    sum
};
static KEPT: [Lists; 2] = [Lists::ALL, HERE];
static NONE: List = List::EMPTY;

fn main() {
    let mut all = Lists::ALL;
    all.b.more = Some(Box::new(7));
    println!("{} {} {}", all.sum(), all.l.first, all.b.more.is_some());
    println!("{} {} {}", SUM, KEPT[0].sum(), KEPT[1].sum());
    println!("{} {}", NONE.first, NONE.more.is_none());
}
