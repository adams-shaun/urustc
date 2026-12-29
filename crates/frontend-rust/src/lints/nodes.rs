//! The lint levels at any node of a unit, for the lints that read the
//! syntax itself: those of the definition around it, then of each
//! attributed node between the two.

use super::{LResult, Levels, Linter, node_key};
use crate::names::walk::{active, children, parents};
use crate::names::{DefKind, FxMap, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};

/// What is around the nodes of the unit asked about last.
#[derive(Default)]
pub(super) struct Nodes {
    unit: Option<Unit>,
}

struct Unit {
    file: u32,
    /// The parent of each node.
    parent: FxMap<u32, u32>,
    /// The definition of each node that is one, but for the bindings: what is
    /// around them in a body has its own attributes.
    defs: FxMap<u32, u32>,
    /// The module or crate whose items are the unit's.
    module: u32,
}

impl Unit {
    fn new(linter: &Linter<'_>, file: u32) -> Unit {
        let k = linter.k;
        let ast = &k.files[file as usize].ast;
        let nodes = linter.nodes_of_defs.get_or_init(|| {
            let mut nodes: FxMap<u32, Vec<(u32, u32)>> = FxMap::default();
            for at in k.own_defs() {
                let def = &k.defs[at as usize];
                let local = matches!(def.kind, DefKind::Local | DefKind::Parameter);
                if def.node != NONE && !local {
                    nodes.entry(def.file).or_default().push((def.node, at));
                }
            }
            nodes
        });
        let own = nodes.get(&file).into_iter().flatten().copied();
        let module = k.modules.iter().find(|module| module.file == file);
        Unit {
            file,
            parent: parents(ast, ast.root()),
            defs: own.collect(),
            module: module
                .map(|module| module.def)
                .filter(|&def| def != NONE)
                .unwrap_or(k.root_def),
        }
    }
}

impl Nodes {
    /// The levels at node `node` of unit `file`, its own attributes among
    /// them if it is an attributed node or a definition.
    pub(super) fn levels(
        &mut self,
        linter: &mut Linter<'_>,
        file: u32,
        node: NodeId,
    ) -> LResult<Levels> {
        if self.unit.as_ref().is_none_or(|unit| unit.file != file) {
            self.unit = Some(Unit::new(linter, file));
        }
        let unit = self.unit.as_ref().expect("just read");
        let source = &linter.k.files[file as usize];
        let ast = &source.ast;
        let mut attributed = Vec::new();
        let mut at = node;
        let def = loop {
            if let Some(&def) = unit.defs.get(&at.index()) {
                break def;
            }
            let up = unit.parent.get(&at.index()).copied();
            // (That of a parameter whose list is settled is no parent.)
            let settled = ast.settled_wrapper(at);
            attributed.extend(settled.filter(|around| up != Some(around.index())));
            if let Kind::Attributed { .. } = ast.node(at).kind {
                // A function's inner attributes are among its own.
                let is_body = up.is_some_and(|up| {
                    matches!(ast.node(NodeId::from_index(up)).kind, Kind::Item(id)
                        if matches!(ast.item(id).kind, ItemKind::Function(_)))
                });
                if !is_body {
                    attributed.push(at);
                }
            }
            match up {
                Some(up) => at = NodeId::from_index(up),
                None => {
                    // (The attributes of a unit are its module's.)
                    if attributed.last() == Some(&ast.root()) {
                        attributed.pop();
                    }
                    break unit.module;
                }
            }
        };
        // Those of an item are the definition's, wherever its node is.
        if let Some(last) = attributed.last()
            && linter.wrappers.get(&node_key(file, at.index())) == Some(last)
        {
            attributed.pop();
        }
        let mut levels = linter.levels(def)?;
        // The scopes' expectations took their levels when evaluated.
        let mut touched = Vec::new();
        for &node in attributed.iter().rev() {
            let effects = linter.node_attrs(file, node)?;
            for effect in effects.iter() {
                linter.apply(&mut levels, file, effect, &mut touched)?;
            }
        }
        Ok(levels)
    }
}

/// The units of the crate that a command line compiles.
pub(super) fn units(linter: &Linter<'_>) -> Vec<u32> {
    let k = linter.k;
    let Some(session) = &linter.expanded.state.config.session else {
        return Vec::new();
    };
    let files = 0..k.files.len() as u32;
    files
        .filter(|&file| k.crate_of_file(file) == session.krate)
        .collect()
}

/// Calls `visit` on every node that configuration keeps in the units of the
/// crate that a command line compiles, in source order.
pub(super) fn visit(linter: &Linter<'_>, mut visit: impl FnMut(u32, NodeId)) {
    for file in units(linter) {
        visit_unit(linter, file, |node| visit(file, node));
    }
}

/// Calls `visit` on every node that configuration keeps in unit `file`, in
/// source order.
pub(super) fn visit_unit(linter: &Linter<'_>, file: u32, mut visit: impl FnMut(NodeId)) {
    let source = &linter.k.files[file as usize];
    let mut stack = vec![source.ast.root()];
    let mut below = Vec::new();
    while let Some(node) = stack.pop() {
        let Some(node) = active(&source.ast, &source.configured, node) else {
            continue;
        };
        visit(node);
        below.clear();
        children(&source.ast, node, &mut below);
        stack.extend(below.iter().rev());
    }
}
