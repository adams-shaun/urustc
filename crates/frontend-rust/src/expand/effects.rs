//! The attributes in effect on expanded syntax.

use std::sync::Arc;

use super::State;
use crate::configuration::{AttrEffect, Effect};
use crate::diagnostics::SourceError;
use crate::memo::Shared;
use crate::names::{FxMap, node_key, walk};
use crate::syntax::{Ast, NodeId};

/// A unit's text (its address and length) and the attributes in effect.
type Asked = ((usize, usize), Arc<[AttrEffect]>);

/// The effects of the attributed nodes asked for once the crate is
/// expanded: its syntax and substitutions no longer change, and typing
/// and linting ask item after item for the same ones.
#[derive(Default)]
pub(super) struct Kept {
    settled: bool,
    /// By unit and node: the unit's text asked with (its address and
    /// length) and the attributes in effect, shared with every asker.
    by_node: Shared<FxMap<u64, Asked>>,
    /// The node that collection asked for last and its attributes: the
    /// steps of one item ask for the same ones.
    last: Shared<Option<(u64, Arc<[AttrEffect]>)>>,
}

impl State {
    /// Notes that the crate is expanded.
    pub(super) fn settle(&mut self) {
        self.effects.settled = true;
    }

    pub(super) fn is_settled(&self) -> bool {
        self.effects.settled
    }

    /// Notes that collection starts, after expansion may have changed the
    /// syntax. Collecting changes none.
    pub(crate) fn start_collection(&self) {
        self.effects.last.take();
    }

    /// [`State::effective_attrs`] for a step of collection.
    pub(crate) fn collected_attrs(
        &self,
        ast: &Ast,
        src: &str,
        file: u32,
        node: NodeId,
    ) -> Result<Arc<[AttrEffect]>, SourceError> {
        let key = node_key(file, node.index());
        if let Some((of, effects)) = &*self.effects.last.borrow()
            && *of == key
        {
            return Ok(Arc::clone(effects));
        }
        let out = self.effective_attrs(ast, src, file, node)?;
        *self.effects.last.borrow_mut() = Some((key, Arc::clone(&out)));
        Ok(out)
    }

    /// Forgets the effects kept: typing and linting are done, and what
    /// lowering asks for it computes.
    pub fn release_effects(&self) {
        self.effects.by_node.take();
    }

    /// The attributes in effect on expanded syntax `node` of unit
    /// `file` ([`walk::effective_attrs`]), whose predicates may read
    /// substituted fragments; expansion checked their gates.
    pub fn effective_attrs(
        &self,
        ast: &Ast,
        src: &str,
        file: u32,
        node: NodeId,
    ) -> Result<Arc<[AttrEffect]>, SourceError> {
        let kept = |mut effects: Vec<AttrEffect>| -> Arc<[AttrEffect]> {
            effects.retain(|e| e.effect == Effect::Keep);
            effects.into()
        };
        if !self.effects.settled {
            return Ok(kept(self.compute_effects(ast, src, file, node)?));
        }
        let key = node_key(file, node.index());
        let unit = (src.as_ptr() as usize, src.len());
        if let Some((of, effects)) = self.effects.by_node.borrow().get(&key)
            && *of == unit
        {
            return Ok(Arc::clone(effects));
        }
        let out = kept(self.compute_effects(ast, src, file, node)?);
        let mut by_node = self.effects.by_node.borrow_mut();
        by_node.insert(key, (unit, Arc::clone(&out)));
        Ok(out)
    }

    /// Every effect of `node`'s attributes, the configuration records
    /// among them ([`walk::attr_effects_with`]).
    pub fn attr_effects(
        &self,
        ast: &Ast,
        src: &str,
        file: u32,
        node: NodeId,
    ) -> Result<Vec<AttrEffect>, SourceError> {
        self.compute_effects(ast, src, file, node)
    }

    fn compute_effects(
        &self,
        ast: &Ast,
        src: &str,
        file: u32,
        node: NodeId,
    ) -> Result<Vec<AttrEffect>, SourceError> {
        let allowance = |_, _: &str| true;
        let mut ext = self.cfg_ext(file, 0, &allowance);
        if let Some(captured) = &mut ext.captured {
            captured.unit = Some(ast);
        }
        walk::attr_effects_with(ast, src, &self.config, node, Some(ext))
    }
}
