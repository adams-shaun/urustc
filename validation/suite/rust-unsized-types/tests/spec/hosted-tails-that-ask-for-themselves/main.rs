//! The type that an impl gives the last field of a struct can depend on
//! whether that struct is sized.

/// How the children of a node are kept.
trait Children {
    type Kept: ?Sized;
}

trait Node {}

impl<T: Node> Children for T {
    type Kept = T;
}

impl<T: Node> Children for [T] {
    type Kept = [T];
}

impl<T: Node> Children for [T; 1] {
    type Kept = T;
}

impl Node for Tree {}

/// `[Tree]` is well formed only if `Tree` is sized, which its last field
/// decides.
struct Tree {
    name: &'static str,
    children: Box<<[Tree] as Children>::Kept>,
}

impl Tree {
    fn depth(&self) -> usize {
        1 + self.children.iter().map(Tree::depth).max().unwrap_or(0)
    }

    fn names(&self) -> String {
        let below: String = self.children.iter().map(Tree::names).collect();
        format!("{}({below})", self.name)
    }
}

/// Two impls may define it, and only their conditions tell which one does.
trait Stored {
    type As: ?Sized;
}

trait Small: Sized {
    fn small(&self) -> usize {
        size_of::<Self>()
    }
}

impl Small for u8 {}

impl<T: Small> Stored for T {
    type As = T;
}

impl<T: Small> Stored for [T; 2] {
    type As = (T, T);
}

impl Stored for str {
    type As = str;
}

struct Pair(<[u8; 2] as Stored>::As);

#[cfg(unsized_tail)]
struct Text(<str as Stored>::As);

#[cfg(unsized_tail)]
fn text(_: Text) {}

struct Pairs {
    first: Option<Pair>,
    rest: Vec<Pair>,
}

fn sum(pair: Pair) -> u32 {
    u32::from(pair.0.0) + u32::from(pair.0.1)
}

fn doubled(pair: &Pair) -> Pair {
    Pair((pair.0.0 * 2, pair.0.1 * 2))
}

/// The tail is an object whose argument an impl defines.
trait Shows<T: ?Sized> {
    fn show(&self) -> String;
}

struct Shown(dyn Shows<<u8 as Stored>::As>);

impl Shows<u8> for u32 {
    fn show(&self) -> String {
        format!("shown {self}")
    }
}

fn shown<'a>(value: &'a (dyn Shows<u8> + 'static)) -> &'a Shown {
    // Both pointers have the vtable of `Shows<u8>`.
    unsafe { &*(value as *const (dyn Shows<u8> + 'static) as *const Shown) }
}

#[cfg(other_object)]
fn not_shown(value: *const dyn Shows<u16>) -> *const Shown {
    value as *const Shown
}

/// An impl for `Box<T>` is none for a box of an unsized type.
trait Content {
    type Inside;
}

impl<T> Content for Box<T> {
    type Inside = Option<T>;
}

struct Opened {
    #[cfg(not(unsized_argument))]
    inside: <Box<u16> as Content>::Inside,
    #[cfg(unsized_argument)]
    inside: <Box<str> as Content>::Inside,
}

struct Leaf(#[allow(dead_code)] u32);

impl Node for Leaf {}

#[cfg(stores_itself)]
impl Node for Endless {}

#[cfg(stores_itself)]
struct Endless {
    only: <[Endless; 1] as Children>::Kept,
}

#[cfg(stores_itself)]
fn endless(_: Endless) {}

fn main() {
    let leaf = |name| Tree {
        name,
        children: Box::new([]),
    };
    let branch = Tree {
        name: "b",
        children: Box::new([leaf("c"), leaf("d")]),
    };
    let tree = Tree {
        name: "a",
        children: Box::new([branch, leaf("e")]),
    };
    println!("{} {}", tree.names(), tree.depth());
    let pairs = Pairs {
        first: Some(Pair((1, 2))),
        rest: vec![Pair((3, 4)), Pair((5, 6))],
    };
    let rest: u32 = pairs.rest.iter().map(doubled).map(sum).sum();
    println!("{:?} {rest} {}", pairs.first.map(sum), 7u8.small());
    println!("{}", shown(&11u32).0.show());
    let opened = Opened { inside: Some(9) };
    println!(
        "{:?} {}",
        opened.inside,
        size_of::<<[Leaf; 1] as Children>::Kept>()
    );
}
