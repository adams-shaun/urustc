//! The storage of borrowed temporaries in the constant machine
//! ([`super::machine`]).
//!
//! A borrow of a temporary makes an object, as one of a local does, and the
//! object ends with the temporary's scope: its statement, block tail or
//! branch, or its `let`'s block if the borrow extends it. The body lists
//! these ends ([`crate::bodies::TempEnd`]). What has no end by then ends
//! with the activation, and so does everything of another crate's body,
//! whose ends are not published: `Cell::new(1).as_ptr()` is a pointer to
//! nothing as soon as its constant is finished.
//!
//! A promoted borrow's storage is static, and a constant's or static's
//! value keeps the temporaries that its own borrows extend.

use super::Lower;
use super::consteval::{EResult, Eval, Stop, Value};
use crate::bodies::{BodyKind, BodyRecord, EndKind, ExtLink, IMPORTED_FILE, Place, StmtKind};
use crate::names::{NONE, node_key};
use crate::types::layout::{MAX_MEMORY, NO_MEMORY, TOO_BIG};

/// Marks a storage key ([`super::data::Data::local_objects`]) that is a
/// temporary's, not a local's.
const TEMPORARY: u32 = 1 << 31;

/// Where the storage ends of an activation's body are listed: at the
/// statements of the body itself, or of the one it is an instance of.
#[derive(Clone, Copy)]
pub(super) struct Listed {
    /// The first statements of the body and of the one that lists them.
    first: u32,
    listed: u32,
}

impl Lower<'_> {
    /// The body that `body` is an instance of, or itself.
    fn template_body(&mut self, body: usize) -> usize {
        let first = self.mono.first_body as usize;
        if body < first {
            return body;
        }
        let key = |body: &BodyRecord| (body.def, body.closure, body.inline);
        if self.data.template_bodies.is_empty() {
            for (at, record) in self.b.bodies[..first].iter().enumerate() {
                self.data.template_bodies.insert(key(record), at);
            }
        }
        let found = self.data.template_bodies.get(&key(&self.b.bodies[body]));
        found.map_or(body, |&at| at)
    }

    /// Records the object that `value`, a borrow at `node` of temporary `v`
    /// of `e`'s activation of `body`, points to as the temporary's storage.
    pub(super) fn borrow_temporary(
        &mut self,
        e: &mut Eval,
        (body, node): (usize, u32),
        v: u32,
        value: &Value,
    ) {
        if self.promoted.contains_key(&node_key(e.frame.file, node)) {
            return;
        }
        let template = self.b.bodies[self.template_body(body)];
        if let BodyKind::Initializer(_) = template.kind
            && (e.frame.file >= IMPORTED_FILE
                || (self.b.static_temps)
                    .binary_search(&(template.values + v))
                    .is_ok())
        {
            return;
        }
        let Some((target, _)) = value.first().and_then(|w| w.target()) else {
            return;
        };
        let key = TEMPORARY | v;
        let known = self.data.local_objects.get(&(e.serial, key));
        if known.is_none_or(|objects| objects.last() != Some(&target)) {
            self.data.expiring.insert(target, ());
            self.record_object(e, key, target);
        }
        e.watched = Some(self.listed(body));
    }

    /// Where the storage ends of `body` are listed.
    pub(super) fn listed(&mut self, body: usize) -> Listed {
        let template = self.template_body(body);
        Listed {
            first: self.b.bodies[body].stmts,
            listed: self.b.bodies[template].stmts,
        }
    }

    /// Ends the storage that ends without a statement before statement
    /// index `at` of block `block`, the next that `e`'s activation runs.
    #[inline(never)]
    pub(super) fn end_temporaries(
        &mut self,
        e: &mut Eval,
        Listed { first, listed }: Listed,
        (block, at): (usize, u32),
    ) {
        let bodies = self.b;
        // A temporary evaluated again has new storage.
        if let Some(stmt) = bodies.stmts.get(at as usize)
            && let StmtKind::Value(value) = stmt.kind
        {
            self.end_objects(e.serial, TEMPORARY | value);
        }
        if e.frame.file >= IMPORTED_FILE {
            return;
        }
        let at = at - first + listed;
        let first = bodies.temp_ends.partition_point(|end| end.at < at);
        for end in &bodies.temp_ends[first..] {
            if end.at != at {
                break;
            }
            if end.block as usize != block {
                continue;
            }
            match end.kind {
                EndKind::Scoped { value, .. } => self.end_objects(e.serial, TEMPORARY | value),
                EndKind::Local(local) => self.end_local(e, local),
                EndKind::Extended(entry) => self.end_extended(e, entry),
                EndKind::Linked { top, floor } => {
                    let mut link = top;
                    while link != floor && link != NONE {
                        let ExtLink { entry, below } = bodies.ext_links[link as usize];
                        self.end_extended(e, entry);
                        link = below;
                    }
                }
            }
        }
    }

    /// Refuses the value of statement `at`, the next that `e`'s activation
    /// runs, where no object can hold it.
    pub(super) fn check_size(&self, e: &Eval, at: u32) -> EResult<()> {
        let layouts = &self.typed.layouts;
        if layouts.immense
            && let Some(stmt) = self.b.stmts.get(at as usize)
            && let StmtKind::Value(value) = stmt.kind
        {
            let ty = self.b.values[e.frame.values + value as usize].ty;
            if self.is_oversized(ty) {
                return Err(Stop::Fault(TOO_BIG));
            }
            if layouts.get(ty).size >= MAX_MEMORY {
                return Err(Stop::Fault(NO_MEMORY));
            }
        }
        Ok(())
    }

    /// Ends extended storage `entry` of `e`'s activation.
    fn end_extended(&mut self, e: &mut Eval, entry: u32) {
        match ExtLink::root(entry) {
            Place::Local(local) => self.end_local(e, local),
            _ => self.end_objects(e.serial, TEMPORARY | entry),
        }
    }
}
