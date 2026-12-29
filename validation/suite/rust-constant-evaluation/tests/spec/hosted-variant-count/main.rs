//! `mem::variant_count` counts the declared variants, also those without
//! values, in constants and lengths and at run time.
#![feature(variant_count)]
use std::mem::variant_count;

enum Void {}

enum Shape {
    Point,
    Line {
        length: u32,
    },
    #[allow(dead_code)]
    Never(!),
}

enum Tree<T> {
    Leaf(T),
    Node(Box<Tree<T>>, Box<Tree<T>>),
}

const COUNTS: [usize; 5] = [
    variant_count::<Void>(),
    variant_count::<Shape>(),
    variant_count::<Tree<String>>(),
    variant_count::<Option<!>>(),
    variant_count::<Result<!, !>>(),
];

struct Names([&'static str; variant_count::<Shape>()]);

static NAMES: Names = Names(["point", "line", "never"]);

trait Counted: Sized {
    const COUNT: usize = variant_count::<Self>() * 10;
}
impl Counted for Shape {}
impl<T> Counted for Tree<T> {}

fn counted<T>() -> usize {
    variant_count::<T>()
}

#[cfg(GENERIC)]
struct Wrong<T>([T; variant_count::<T>()]);

#[cfg(LENGTH)]
static WRONG: [u8; variant_count::<Shape>()] = [0; 2];

fn describe(shape: &Shape) -> String {
    match shape {
        Shape::Point => NAMES.0[0].into(),
        Shape::Line { length } => format!("{} {length}", NAMES.0[1]),
        Shape::Never(never) => *never,
    }
}

fn depth<T>(tree: &Tree<T>) -> usize {
    match tree {
        Tree::Leaf(_) => 1,
        Tree::Node(left, right) => 1 + depth(left).max(depth(right)),
    }
}

fn main() {
    println!("{COUNTS:?} {} {}", Shape::COUNT, Tree::<u8>::COUNT);
    println!(
        "{} {} {}",
        counted::<Shape>(),
        counted::<Option<u8>>(),
        counted::<u8>()
    );
    println!(
        "{} {}",
        describe(&Shape::Point),
        describe(&Shape::Line { length: 4 })
    );
    let tree = Tree::Node(Box::new(Tree::Leaf(1)), Box::new(Tree::Leaf(2)));
    println!("{} {}", depth(&tree), NAMES.0[2]);
}
