//! The lint levels at any node of the crate.
//!
//! A lint that runs over the typed crate knows the node it is about and not
//! the scopes around it. The levels there are those of the innermost
//! definition around the node, then the attributes between the two, from the
//! outside in. The parents of a file's nodes are found once, when a lint
//! first asks about the file, so a crate that nothing is said of pays for
//! none.

use super::{LResult, Levels, LintError, Linter};
use crate::names::{Crate, DefKind, FxMap, NONE, node_key, walk};
use crate::syntax::{Ast, Kind, NodeId};

/// What [`Linter::levels_around`] has found so far.
#[derive(Default)]
pub(super) struct Places {
    /// Each item by its syntax, `node_key(file, node)`.
    items: FxMap<u64, u32>,
    /// The parent of each node, by file.
    parents: FxMap<u32, Vec<u32>>,
    /// The levels last asked for, by the attributed node or item they are of.
    last: Option<(u64, Levels)>,
}

/// The parent of every node of `ast` below its root, or [`NONE`].
fn parents(ast: &Ast) -> Vec<u32> {
    let mut parents = vec![NONE; ast.nodes().len()];
    let mut stack = vec![ast.root()];
    let mut below = Vec::new();
    while let Some(node) = stack.pop() {
        below.clear();
        walk::children(ast, node, &mut below);
        for &child in &below {
            parents[child.index() as usize] = node.index();
        }
        stack.extend_from_slice(&below);
    }
    parents
}

/// The definitions that syntax belongs to, with the impl blocks.
fn items(k: &Crate) -> FxMap<u64, u32> {
    let mut items = FxMap::default();
    let mut blocks = Vec::new();
    for def in k.own_defs() {
        let d = &k.defs[def as usize];
        if d.file == NONE || d.node == NONE {
            continue;
        }
        match d.kind {
            DefKind::Module
            | DefKind::Function
            | DefKind::Struct
            | DefKind::Enum
            | DefKind::Variant
            | DefKind::Trait
            | DefKind::TraitAlias
            | DefKind::Alias
            | DefKind::Const
            | DefKind::Static
            | DefKind::Macro
            | DefKind::ExternCrate
            | DefKind::ForeignType => {
                items.entry(node_key(d.file, d.node)).or_insert(def);
            }
            DefKind::SelfType => blocks.push((node_key(d.file, d.node), def)),
            _ => {}
        }
    }
    // A type's or a trait's own `Self` is no other item.
    for (key, def) in blocks {
        items.entry(key).or_insert(def);
    }
    items
}

impl Linter<'_> {
    /// The parent of node `node` of unit `file`, or [`NONE`].
    pub(crate) fn parent_of(&mut self, file: u32, node: NodeId) -> u32 {
        let k = self.k;
        let parents = (self.places.parents.entry(file))
            .or_insert_with(|| parents(&k.files[file as usize].ast));
        parents.get(node.index() as usize).copied().unwrap_or(NONE)
    }

    /// The innermost item, variant or impl block at or around node `node` of
    /// unit `file`; at the top of a file, its module.
    pub(crate) fn item_around(&mut self, file: u32, mut node: NodeId) -> u32 {
        loop {
            if let Some(def) = self.item_at(file, node) {
                return def;
            }
            match self.parent_of(file, node) {
                NONE => return self.module_of(file),
                parent => node = NodeId::from_index(parent),
            }
        }
    }

    /// The item, variant or impl block that node `node` of unit `file` is.
    pub(crate) fn item_at(&mut self, file: u32, node: NodeId) -> Option<u32> {
        if self.places.items.is_empty() {
            self.places.items = items(self.k);
        }
        let at = node_key(file, node.index());
        self.places.items.get(&at).copied()
    }

    /// The module whose items unit `file` holds.
    fn module_of(&self, file: u32) -> u32 {
        let k = self.k;
        let mut held = self.module_files.iter();
        (held.find(|&(_, &unit)| unit == file)).map_or(k.root_def, |(&def, _)| def)
    }

    /// The levels at node `node` of unit `file`.
    pub(crate) fn levels_around(&mut self, file: u32, node: NodeId) -> LResult<Levels> {
        let k = self.k;
        let ast = &k.files[file as usize].ast;
        let mut wrappers = Vec::new();
        let mut at = node;
        // The innermost node with attributes decides, or its item does.
        let (def, first) = loop {
            if let Some(def) = self.item_at(file, at) {
                break (def, node_key(file, at.index()));
            }
            if matches!(ast.node(at).kind, Kind::Attributed { .. }) {
                wrappers.push(at);
            }
            match self.parent_of(file, at) {
                NONE => break (self.module_of(file), node_key(file, ast.root().index())),
                parent => at = NodeId::from_index(parent),
            }
        };
        let key = wrappers
            .first()
            .map_or(first, |w| node_key(file, w.index()));
        if let Some((known, levels)) = self.places.last
            && known == key
        {
            return Ok(levels);
        }
        let mut levels = self.levels(def)?;
        let source = &k.files[file as usize];
        // The scopes' expectations took their levels when evaluated.
        let mut touched = Vec::new();
        for &wrapper in wrappers.iter().rev() {
            // A file's own attributes are its module's.
            if wrapper == ast.root() {
                continue;
            }
            let effects = (self.expanded.state)
                .effective_attrs(ast, &source.text, file, wrapper)
                .map_err(|error| LintError::new(file, error.offset, error.message))?;
            for effect in effects.iter() {
                self.apply(&mut levels, file, effect, &mut touched)?;
            }
        }
        self.places.last = Some((key, levels));
        Ok(levels)
    }
}
