// What a procedure states of a unique reference must not depend on how deep
// the type is or on which type is asked about first. A type that holds
// itself behind a pointer is as free to move as any other. One that holds a
// pinned value is not, however deep the value is.
use std::marker::PhantomPinned;

struct List {
    value: u64,
    next: Option<Box<List>>,
}

/// Two types that lead to each other.
struct Tree {
    value: u64,
    branches: Vec<Branch>,
}
struct Branch {
    value: u64,
    tree: Option<Box<Tree>>,
}

/// Points into itself once pinned.
struct Knot {
    value: u64,
    itself: *mut u64,
    _pin: PhantomPinned,
}

struct In<T>(T, u64);
type Four<T> = In<In<In<In<T>>>>;
type Sixteen<T> = Four<Four<Four<Four<T>>>>;
type Deep<T> = Sixteen<Sixteen<Sixteen<T>>>;

fn four<T>(value: T) -> Four<T> {
    In(In(In(In(value, 1), 2), 3), 4)
}
fn sixteen<T>(value: T) -> Sixteen<T> {
    four(four(four(four(value))))
}
fn deep<T>(value: T) -> Deep<T> {
    sixteen(sixteen(sixteen(value)))
}

#[unsafe(no_mangle)]
#[inline(never)]
fn list(first: &mut List, second: &mut List) -> u64 {
    first.value += 1;
    second.value += 10;
    first.value
}
#[unsafe(no_mangle)]
#[inline(never)]
fn tree(tree: &mut Tree, branch: &mut Branch) -> u64 {
    tree.value += 1;
    branch.value += 10;
    tree.value
}

// The outermost type comes first, then ones that it holds.
#[unsafe(no_mangle)]
#[inline(never)]
fn outer(all: &mut Deep<u64>) -> u64 {
    all.1 += 1;
    all.1
}
#[unsafe(no_mangle)]
#[inline(never)]
fn middle(some: &mut Sixteen<Sixteen<u64>>) -> u64 {
    some.1 += 1;
    some.1
}
#[unsafe(no_mangle)]
#[inline(never)]
fn inner(few: &mut Sixteen<u64>) -> u64 {
    few.1 += 1;
    few.1
}

#[unsafe(no_mangle)]
#[inline(never)]
fn knotted(all: &mut Deep<Knot>) -> u64 {
    all.1 += 1;
    all.1
}
#[unsafe(no_mangle)]
#[inline(never)]
fn knot(one: &mut Knot) -> u64 {
    one.value = 1;
    unsafe { *one.itself = 2 };
    one.value
}

fn main() {
    let mut first = List { value: 1, next: None };
    let mut second = List { value: 2, next: None };
    println!("{} {}", list(&mut first, &mut second), list(&mut second, &mut first));
    first.next = Some(Box::new(second));
    let next = first.next.as_deref().map(|list| list.value);
    println!("{} {next:?}", first.value);

    let mut whole = Tree { value: 1, branches: Vec::new() };
    let mut branch = Branch { value: 2, tree: None };
    println!("{}", tree(&mut whole, &mut branch));
    whole.branches.push(branch);
    let below = whole.branches.pop().map(|b| (b.value, b.tree.is_none()));
    println!("{} {below:?}", whole.value);

    let mut nested = deep(7u64);
    println!("{} {} {}", outer(&mut nested), inner(&mut sixteen(7)), middle(&mut sixteen(sixteen(7))));

    let mut value = Knot { value: 0, itself: std::ptr::null_mut(), _pin: PhantomPinned };
    value.itself = &raw mut value.value;
    println!("{}", knot(&mut value));
    println!("{}", knotted(&mut deep(value)));
}
