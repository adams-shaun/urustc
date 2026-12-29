//! Generated bodies whose frames would hold themselves.
//!
//! `async fn f(n: u32) { f(n - 1).await }` keeps the future of its own
//! call: a value of infinite size, unless a pointer is between the two
//! (`Box::pin(f(n - 1)).await`). rustc finds this as it lays out each
//! coroutine over its own generics (E0733), whether or not the program
//! uses it. A layout that needs one of a type parameter is not known, and
//! what follows in the same frame is not looked at.

use super::{Analysis, LIMIT};
use crate::bodies::Bodies;
use crate::drops::Plan;
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::NodeId;
use crate::types::ty::{List, TyId, TyKind};
use crate::types::{TypeError, Typed};

const RECURSION: &str = "recursion in a generated body requires boxing";

/// How many frames hold each other before their types count as endless
/// (`f::<(T, T)>` within `f::<T>`): rustc's default recursion limit.
const DEPTH: usize = 128;

/// Refuses the first of the crate's generated bodies whose frame would hold
/// itself, now that [`super::witnesses`] states what each one's suspensions
/// hold.
pub fn check(k: &Crate, typed: &mut Typed, b: &Bodies, plan: &Plan) -> Result<(), TypeError> {
    let mut roots: Vec<(TyId, u32)> = Vec::new();
    let mut templates: FxMap<u32, u32> = FxMap::default();
    for (at, body) in b.bodies.iter().enumerate() {
        let id = body.closure;
        let shape = typed.types.closures.get(id as usize);
        if shape.is_some_and(|s| s.generated.is_some())
            && typed.closures.recs[id as usize].origin.is_none()
            && templates.insert(id, at as u32).is_none()
        {
            let targs = typed.types.closures[id as usize].identity;
            let root = typed.types.intern(TyKind::Closure {
                id,
                args: List::EMPTY,
                targs,
            });
            roots.push((root, id));
        }
    }
    if roots.is_empty() {
        return Ok(());
    }
    let mut walk = Walk {
        typed,
        saved: None,
        done: FxMap::default(),
        owner: NONE,
    };
    // Suspensions hold no less than frames save, and are stated already.
    if walk.first(&roots)?.is_none() {
        return Ok(());
    }
    walk.done.clear();
    walk.saved = Some(Exact {
        b,
        plan,
        templates,
        known: FxMap::default(),
        work: 0,
    });
    let Some(id) = walk.first(&roots)? else {
        return Ok(());
    };
    let rec = &walk.typed.closures.recs[id as usize];
    let of = &k.defs[rec.def as usize];
    let (file, node) = match rec.of_fn {
        true => (of.file, of.node),
        false => (rec.file, rec.node),
    };
    let node = NodeId::from_index(node);
    let at = k.files[file as usize].ast.node(node).span.lo;
    Err(TypeError::new(file, at, RECURSION))
}

/// The search for a frame that holds itself.
struct Walk<'a> {
    typed: &'a mut Typed,
    /// The frames themselves, instead of what suspensions hold.
    saved: Option<Exact<'a>>,
    /// Whether each finished type's layout is known.
    done: FxMap<TyId, bool>,
    /// The function of the body searched from.
    owner: u32,
}

struct Exact<'a> {
    b: &'a Bodies,
    plan: &'a Plan,
    /// The body of each of the crate's generated closures.
    templates: FxMap<u32, u32>,
    /// What its frame saves, in the order of the first writes.
    known: FxMap<u32, Vec<TyId>>,
    work: u64,
}

/// A type whose parts are being visited.
struct Open {
    ty: TyId,
    parts: Vec<TyId>,
    next: usize,
}

impl Walk<'_> {
    /// The first of `roots` met within itself, or another on that cycle.
    fn first(&mut self, roots: &[(TyId, u32)]) -> Result<Option<u32>, TypeError> {
        for &(root, id) in roots {
            self.owner = self.typed.closures.recs[id as usize].def;
            if let Some(found) = self.search(root)? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    fn search(&mut self, root: TyId) -> Result<Option<u32>, TypeError> {
        let mut path: Vec<Open> = Vec::new();
        let mut at: FxMap<TyId, usize> = FxMap::default();
        let mut entered = Some(root);
        loop {
            if let Some(ty) = entered.take()
                && self.done.get(&ty) != Some(&true)
            {
                if let Some(&from) = at.get(&ty) {
                    return Ok(self.generated(&path[from..]));
                }
                let parts = match self.done.get(&ty) {
                    Some(_) => None,
                    None => self.parts(ty)?,
                };
                let Some(parts) = parts else {
                    // No holder's layout is known either.
                    for open in &path {
                        if !matches!(self.typed.types.kind(open.ty), TyKind::Opaque { .. }) {
                            self.done.insert(open.ty, false);
                        }
                    }
                    return Ok(None);
                };
                at.insert(ty, path.len());
                path.push(Open { ty, parts, next: 0 });
                if path.len() > DEPTH && path.len().is_multiple_of(DEPTH) {
                    let frames = path.iter().filter(|o| self.frame_of(o.ty).is_some());
                    if frames.count() > DEPTH {
                        return Ok(self.generated(&path));
                    }
                }
            }
            let Some(open) = path.last_mut() else {
                return Ok(None);
            };
            if let Some(&part) = open.parts.get(open.next) {
                open.next += 1;
                entered = Some(part);
                continue;
            }
            self.done.insert(open.ty, true);
            at.remove(&open.ty);
            path.pop();
        }
    }

    /// The first generated body of the crate among `path`.
    fn generated(&self, path: &[Open]) -> Option<u32> {
        (path.iter().filter_map(|o| self.frame_of(o.ty)))
            .find(|&id| self.typed.closures.recs[id as usize].origin.is_none())
    }

    fn frame_of(&self, ty: TyId) -> Option<u32> {
        match self.typed.types.kind(ty) {
            TyKind::Closure { id, .. } => {
                (self.typed.types.closures[id as usize].generated).map(|_| id)
            }
            _ => None,
        }
    }

    /// The types whose layouts the layout of `ty` needs, regions erased;
    /// `None` when it depends on a type parameter.
    fn parts(&mut self, ty: TyId) -> Result<Option<Vec<TyId>>, TypeError> {
        let types = &self.typed.types;
        if !(types.has_params(ty) || types.has_projections(ty) || types.may_name_generated(ty)) {
            return Ok(Some(Vec::new()));
        }
        let mut parts = match types.kind(ty) {
            TyKind::Param { .. } => return Ok(None),
            TyKind::Projection { .. } => match self.typed.normalize(ty) {
                same if same == ty => return Ok(None),
                normal => vec![normal],
            },
            TyKind::Opaque { .. } => match self.typed.hidden_value(ty, self.owner) {
                Some(hidden) => vec![hidden],
                None => return Ok(None),
            },
            TyKind::Tuple(items) => types.list(items).to_vec(),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Pattern { base: elem, .. } => vec![elem],
            TyKind::Adt { def, .. } if def == self.typed.adts.phantom_data => Vec::new(),
            TyKind::Adt { def, args, targs } => {
                let mut fields = Vec::new();
                self.typed.auto_fields(def, args, targs, &mut fields);
                fields
            }
            TyKind::Closure { id, targs, .. } => {
                let mut held = match types.closures[id as usize].generated {
                    Some(_) => self.held(id)?,
                    None => Vec::new(),
                };
                let types = &mut self.typed.types;
                for held in &mut held {
                    *held = types.applied(id, targs, *held);
                }
                let fields = types.closure_fields(id, targs);
                held.extend_from_slice(types.list(fields));
                held
            }
            _ => Vec::new(),
        };
        for part in &mut parts {
            // (Under a closure's own arguments, a projection may select.)
            if self.typed.types.has_projections(*part) {
                *part = self.typed.normalize(*part);
            }
            *part = self.typed.types.erase_regions(*part);
        }
        Ok(Some(parts))
    }

    /// What the frame of generated body `id` holds beside its captures.
    fn held(&mut self, id: u32) -> Result<Vec<TyId>, TypeError> {
        if let Some(exact) = &mut self.saved
            && let Some(&at) = exact.templates.get(&id)
        {
            if let Some(known) = exact.known.get(&id) {
                return Ok(known.clone());
            }
            let analysis = Analysis::new(self.typed, exact.b, exact.plan, at, at, &mut exact.work);
            let saved = analysis.saved_types();
            let saved = saved.ok_or_else(|| TypeError::new(0, 0, LIMIT))?;
            exact.known.insert(id, saved.clone());
            return Ok(saved);
        }
        let types = &self.typed.types;
        let held = types.closures[id as usize].witnesses;
        Ok(held.map_or(Vec::new(), |held| types.list(held).to_vec()))
    }
}
