//! Which parts of a callable type its own binder's lifetimes name.
//!
//! Code generation erases lifetimes, and yet `for<'a> fn(&'a u8) -> &'a u8`
//! and `for<'a> fn(&'a u8) -> &'static u8` stay two types: each may have an
//! impl of its own, and `Any` tells them apart, or a value could leave with
//! a longer lifetime than it came with. So an erased function pointer or
//! object says in its binder word what the lifetimes no longer do. The word
//! names the [`Places`] of the binder's lifetimes.
//!
//! The places lead through the type as it is written, so that what a type
//! parameter stands for moves nothing. They are a graph and not a list of
//! paths: a type that names another one twice at each of thirty levels has
//! too many paths to list.

use std::convert::Infallible;
use std::hash::Hash;

use crate::metadata::Binder;
use crate::names::{FxMap, NONE};

use super::{List, Region, TyId, TyKind, Types};

/// A step from a type to one of its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step<D> {
    /// The part of this number: the lifetimes, then the types.
    Part(u32),
    /// The value of an object's equality, by its associated type. Each crate
    /// lists the equalities in the order of its own numbers.
    Value(D),
}

/// Where a [`Step`] ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Link {
    Lifetime(u32),
    Node(u32),
}

/// Where a callable type names its binder's lifetimes. A node has the steps
/// from one of its types to the parts that name one, and to the lifetimes
/// themselves. The last node is the callable type, and each comes after those
/// that it leads to. `D` names an associated type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places<D> {
    pub nodes: Vec<Vec<(Step<D>, Link)>>,
}

/// The nodes that [`Places::ordered`] has reached.
struct Ordered<'a, D> {
    from: &'a [Vec<(Step<D>, Link)>],
    /// The new number of each node.
    seen: Vec<u32>,
    lifetimes: FxMap<u32, u32>,
    nodes: Vec<Vec<(Step<D>, Link)>>,
}

impl<D: Copy> Places<D> {
    /// The places with other names of the associated types.
    pub fn renamed<E, X>(&self, mut name: impl FnMut(D) -> Result<E, X>) -> Result<Places<E>, X> {
        let mut step = |&(step, link): &(Step<D>, Link)| {
            Ok(match step {
                Step::Part(at) => (Step::Part(at), link),
                Step::Value(of) => (Step::Value(name(of)?), link),
            })
        };
        let nodes = (self.nodes.iter())
            .map(|node| node.iter().map(&mut step).collect())
            .collect::<Result<_, X>>()?;
        Ok(Places { nodes })
    }

    /// The places as words: how many lifetimes they name, then each node with
    /// the number of its steps.
    fn words(&self, mut value: impl FnMut(D, &mut Vec<u32>)) -> Vec<u32> {
        let lifetime = |&(_, link): &(Step<D>, Link)| match link {
            Link::Lifetime(number) => number + 1,
            Link::Node(_) => 0,
        };
        let count = self.nodes.iter().flatten().map(lifetime).max();
        let mut out = vec![count.unwrap_or(0)];
        for node in &self.nodes {
            out.push(node.len() as u32);
            for &(step, link) in node {
                match step {
                    Step::Part(at) => out.push(at),
                    Step::Value(of) => value(of, &mut out),
                }
                out.push(match link {
                    Link::Node(at) => at << 1,
                    Link::Lifetime(number) => number << 1 | 1,
                });
            }
        }
        out
    }
}

impl<D: Copy + Ord> Places<D> {
    /// The places with the steps of each node in order, and nodes and
    /// lifetimes numbered as a walk in that order meets them: equal for two
    /// types that name their lifetimes in the same places.
    pub fn ordered(mut self) -> Places<D> {
        for node in &mut self.nodes {
            node.sort_unstable_by_key(|&(step, _)| step);
        }
        let mut ordered = Ordered {
            from: &self.nodes,
            seen: vec![NONE; self.nodes.len()],
            lifetimes: FxMap::default(),
            nodes: Vec::with_capacity(self.nodes.len()),
        };
        if let Some(last) = self.nodes.len().checked_sub(1) {
            ordered.node(last as u32);
        }
        Places {
            nodes: ordered.nodes,
        }
    }
}

impl<D: Copy> Ordered<'_, D> {
    fn node(&mut self, at: u32) -> u32 {
        if self.seen[at as usize] != NONE {
            return self.seen[at as usize];
        }
        let mut node = self.from[at as usize].clone();
        for (_, link) in &mut node {
            *link = match *link {
                Link::Node(to) => Link::Node(self.node(to)),
                Link::Lifetime(own) => {
                    let next = self.lifetimes.len() as u32;
                    Link::Lifetime(*self.lifetimes.entry(own).or_insert(next))
                }
            };
        }
        self.nodes.push(node);
        self.seen[at as usize] = self.nodes.len() as u32 - 1;
        self.seen[at as usize]
    }
}

impl Places<u32> {
    /// The places that `words` list.
    fn read(words: &[u32]) -> Places<u32> {
        let mut nodes = Vec::new();
        let mut rest = words.get(1..).unwrap_or(&[]);
        while let [count, more @ ..] = rest {
            let (node, after) = more.split_at(2 * *count as usize);
            let step = |&[step, link]: &[u32; 2]| {
                let step = match step & VALUE {
                    0 => Step::Part(step),
                    _ => Step::Value(step & !VALUE),
                };
                let link = match link & 1 {
                    0 => Link::Node(link >> 1),
                    _ => Link::Lifetime(link >> 1),
                };
                (step, link)
            };
            nodes.push(node.as_chunks().0.iter().map(step).collect());
            rest = after;
        }
        Places { nodes }
    }
}

/// The bit of a word for a [`Step::Value`].
const VALUE: u32 = 1 << 31;

/// The bit of a binder word that names a list. Another word is the number
/// of lifetimes its binder declares, named by the type's regions.
const LISTED: u32 = 1 << 31;

/// The binder word of a callable type. How many lifetimes it stands for is
/// for [`Types::binder_count`] to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Binders(u32);

impl Binders {
    pub const NONE: Binders = Binders(0);

    /// The word of a binder that declares `count` lifetimes.
    pub fn declared(count: u32) -> Binders {
        debug_assert!(count & LISTED == 0);
        Binders(count)
    }

    pub fn is_none(self) -> bool {
        self == Binders::NONE
    }

    fn is_listed(self) -> bool {
        self.0 & LISTED != 0
    }

    /// The word in an object shape's list.
    pub(super) fn raw(self) -> u32 {
        self.0
    }

    pub(super) fn from_raw(word: u32) -> Binders {
        Binders(word)
    }
}

/// A node being found: its steps, to lifetimes by the binder's own numbers.
type Node = Vec<(Step<u32>, Link)>;

struct Walk<'a> {
    types: &'a Types,
    /// The node of each type met so many binders down, if it has one.
    found: FxMap<(TyId, u32), Option<u32>>,
    /// The nodes by what they say.
    nodes: FxMap<Node, u32>,
}

impl Types {
    /// How many lifetimes a binder with word `word` has.
    pub fn binder_count(&self, word: Binders) -> u32 {
        match word.is_listed() {
            false => word.0,
            true => self.binder_words(word)[0],
        }
    }

    /// The words that tell binder word `word` from others in this crate.
    pub fn binder_words(&self, word: Binders) -> &[u32] {
        match word.is_listed() {
            false => &[],
            true => self.list(List(word.0 & !LISTED)),
        }
    }

    /// The places of binder word `word`; `None` if the type's regions tell.
    pub fn binder_places(&self, word: Binders) -> Option<Places<u32>> {
        (word.is_listed()).then(|| Places::read(self.binder_words(word)))
    }

    /// The word of another crate's binder, whose associated type `name`
    /// finds.
    pub fn binder_of(&mut self, binder: &Binder, name: impl Fn((u32, u32)) -> u32) -> Binders {
        match binder {
            &Binder::Declared(count) => Binders::declared(count),
            Binder::Places(places) => {
                let Ok(places) = places.renamed(|of| Ok::<_, Infallible>(name(of)));
                self.intern_binder(&places.ordered().words(value))
            }
        }
    }

    /// Binder word `word` of table `from` in this table.
    pub fn binder_from(&mut self, from: &Types, word: Binders) -> Binders {
        match word.is_listed() {
            false => word,
            true => self.intern_binder(from.binder_words(word)),
        }
    }

    /// Object shape `words` of table `from` in this table.
    pub fn shape_from(&mut self, from: &Types, words: &[u32]) -> List {
        let binders = self.binder_from(from, Binders(words[1])).0;
        if binders == words[1] {
            return self.intern_list(words);
        }
        let mut words = words.to_vec();
        words[1] = binders;
        self.intern_list(&words)
    }

    /// The binder word of callable type `ty`: a function pointer's or an
    /// object's.
    fn binder(&self, ty: TyId) -> Binders {
        match self.kind(ty) {
            TyKind::Function { binders, .. } => binders,
            TyKind::Dynamic { shape, .. } => Binders(self.list(shape)[1]),
            _ => Binders::NONE,
        }
    }

    /// The word of `ty` with its regions erased, by its list; `None` if it
    /// has none or one already.
    pub(super) fn erased_binder(&self, ty: TyId) -> Option<Vec<u32>> {
        let word = self.binder(ty);
        (!word.is_none() && !word.is_listed()).then(|| self.binding(ty))
    }

    /// Interns the list `binding` of an erased binder.
    pub(super) fn intern_binder(&mut self, binding: &[u32]) -> Binders {
        match binding {
            [0, ..] => Binders::NONE,
            _ => Binders(LISTED | self.intern_list(binding).0),
        }
    }

    /// The word of the list `binding` if it is interned.
    pub(super) fn find_binder(&self, binding: &[u32]) -> Option<Binders> {
        match binding {
            [0, ..] => Some(Binders::NONE),
            _ => self.find_list(binding).map(|list| Binders(LISTED | list.0)),
        }
    }

    /// Whether callable types `a` and `b`, one of whose regions may be
    /// erased, bind lifetimes in the same places. While typing, where erased
    /// types say nothing about them, any two do.
    pub fn same_binding(&self, a: TyId, b: TyId) -> bool {
        if a == b || !self.keeps_binders() {
            return true;
        }
        let [x, y] = [a, b].map(|t| self.binder(t));
        if x == y && (x.is_none() || x.is_listed()) {
            return true;
        }
        if x.is_listed() && y.is_listed() {
            return false;
        }
        // Where a projection is, its value's lifetimes are not known.
        if self.has_projections(a) || self.has_projections(b) {
            return self.binder_count(x) == self.binder_count(y);
        }
        self.binding(a) == self.binding(b)
    }

    /// Whether object shapes `s` and `t` agree but for their binders, which
    /// region erasure clears for the typer ([`Types::erased_shape`]: a
    /// closure over `&dyn Fn(&str) -> usize` meets its erased
    /// `FnOnce<(&dyn Fn(&str) -> usize,)>` application). Later an erased
    /// one's has as many lifetimes as another's.
    pub fn same_erased_shape(&self, s: List, t: List) -> bool {
        if s == t {
            return true;
        }
        let (x, y) = (self.list(s), self.list(t));
        let (p, q) = (Binders(x[1]), Binders(y[1]));
        let binders = !self.keeps_binders()
            || !(p.is_listed() && q.is_listed()) && self.binder_count(p) == self.binder_count(q);
        binders && x.len() == y.len() && x[0] == y[0] && x[2..] == y[2..]
    }

    /// Whether objects `a` and `b` have one principal, equalities and auto
    /// traits, and binders that agree ([`Types::same_binding`]).
    pub fn same_object(&self, a: TyId, b: TyId) -> bool {
        let (TyKind::Dynamic { shape: s, .. }, TyKind::Dynamic { shape: t, .. }) =
            (self.kind(a), self.kind(b))
        else {
            return false;
        };
        let (x, y) = (self.list(s), self.list(t));
        x.len() == y.len() && x[0] == y[0] && x[2..] == y[2..] && self.same_binding(a, b)
    }

    /// The words of `ty`'s binder ([`Places::words`]).
    pub fn binding(&self, ty: TyId) -> Vec<u32> {
        let word = self.binder(ty);
        if word.is_listed() {
            return self.binder_words(word).to_vec();
        }
        self.places(ty, word).words(value)
    }

    /// The words of `ty`'s binder with other names of the associated types,
    /// which every crate that gives them the same names finds alike.
    pub fn binding_by<const N: usize>(&self, ty: TyId, name: impl Fn(u32) -> [u32; N]) -> Vec<u32> {
        let word = self.binder(ty);
        let places = (self.binder_places(word)).unwrap_or_else(|| self.places(ty, word));
        let Ok(places) = places.renamed(|of| Ok::<_, Infallible>(name(of)));
        places.ordered().words(|of, out| {
            out.push(VALUE);
            out.extend(of);
        })
    }

    /// The places of callable type `ty` with its regions, whose binder is
    /// `word`.
    fn places(&self, ty: TyId, word: Binders) -> Places<u32> {
        if word.is_none() {
            return Places { nodes: Vec::new() };
        }
        let mut walk = Walk {
            types: self,
            found: FxMap::default(),
            nodes: FxMap::default(),
        };
        let whole = walk.parts(ty, None);
        let mut nodes = vec![Node::new(); walk.nodes.len()];
        for (node, at) in walk.nodes {
            nodes[at as usize] = node;
        }
        nodes.extend((!whole.is_empty()).then_some(whole));
        Places { nodes }.ordered()
    }
}

/// Adds the word of a [`Step::Value`].
fn value(of: u32, out: &mut Vec<u32>) {
    out.push(VALUE | of);
}

impl Walk<'_> {
    /// The node of type `t`, `depth` binders down.
    fn node(&mut self, t: TyId, depth: u32) -> Option<u32> {
        if !self.types.has_regions(t) {
            return None;
        }
        if let Some(&done) = self.found.get(&(t, depth)) {
            return done;
        }
        let node = self.parts(t, Some(depth));
        let next = self.nodes.len() as u32;
        let at = (!node.is_empty()).then(|| *self.nodes.entry(node).or_insert(next));
        self.found.insert((t, depth), at);
        at
    }

    /// The steps from type `t`, `depth` binders down, or the callable type
    /// itself.
    fn parts(&mut self, t: TyId, depth: Option<u32>) -> Node {
        let mut out = Node::new();
        let types = self.types;
        let outer = depth.unwrap_or(0);
        let below = |levels: u32| depth.map_or(0, |depth| depth + levels);
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                lifetime(&mut out, 0, region, outer);
                self.part(&mut out, Step::Part(1), referent, outer);
            }
            TyKind::Function { params, result, .. } => {
                let params = types.list(params);
                self.each(&mut out, 0, params, below(1));
                let count = params.len() as u32;
                self.part(&mut out, Step::Part(count), result, below(1));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let inner = below(types.object_level(types.list(shape)));
                let assoc = types.dyn_shape(shape).assoc;
                let targs = types.list(targs);
                let (targs, values) = targs.split_at(targs.len() - assoc.len());
                let count = lifetimes(&mut out, types.list(args), inner);
                self.each(&mut out, count, targs, inner);
                for (&of, &t) in assoc.iter().zip(values) {
                    self.part(&mut out, Step::Value(of), t, inner);
                }
                if depth.is_some() {
                    lifetime(&mut out, count + targs.len() as u32, region, outer);
                }
            }
            TyKind::Adt { args, targs, .. } => {
                let count = lifetimes(&mut out, types.list(args), outer);
                self.each(&mut out, count, types.list(targs), outer);
            }
            TyKind::FnItem { targs: items, .. }
            | TyKind::Closure { targs: items, .. }
            | TyKind::Tuple(items) => self.each(&mut out, 0, types.list(items), outer),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. }
            | TyKind::Pointer { pointee: elem, .. } => {
                self.part(&mut out, Step::Part(0), elem, outer);
            }
            // What a projection is, its lifetimes do not tell.
            TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::Never
            | TyKind::Prim(_)
            | TyKind::Foreign { .. }
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => {}
        }
        out
    }

    fn part(&mut self, out: &mut Node, step: Step<u32>, t: TyId, depth: u32) {
        out.extend(self.node(t, depth).map(|node| (step, Link::Node(node))));
    }

    /// The parts `list`, the first of which is number `from`.
    fn each(&mut self, out: &mut Node, from: u32, list: &[TyId], depth: u32) {
        for (at, &t) in (from..).zip(list) {
            self.part(out, Step::Part(at), t, depth);
        }
    }
}

/// The steps to those of the regions `list` that are the binder's, `depth`
/// binders down; how many regions the list has.
fn lifetimes(out: &mut Node, list: &[u32], depth: u32) -> u32 {
    for (at, &raw) in (0..).zip(list) {
        lifetime(out, at, Region::from_raw(raw), depth);
    }
    list.len() as u32
}

fn lifetime(out: &mut Node, at: u32, region: Region, depth: u32) {
    if let Some((up, own)) = region.as_bound()
        && up == depth
    {
        out.push((Step::Part(at), Link::Lifetime(own)));
    }
}
