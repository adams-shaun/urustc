//! The lifetime parameters of an item and the outlives predicates that its
//! bounds and where-clauses write, in source order; and which lifetimes a
//! signature's types name, for rustc's rule of early bound ones.

use super::elab::{Lower, Mode};
use super::ty::{Region, TyId, TyKind};
use super::{Cx, Generics, LifetimeParam, Predicate, Subject, TResult, UNSUPPORTED};
use crate::names::{DefKind, NONE, Ns};
use crate::syntax::{GenericKind, ItemKind, Kind, ListId, NodeId};

/// [`Cx::mark_parameters`] classes of a parameter's appearances.
pub(super) const INPUT: u8 = 1;
pub(super) const OUTPUT: u8 = 2;
pub(super) const BOUND: u8 = 4;

/// rustc's late-bound rule: a lifetime is early bound when a bound or
/// where-clause names it, or when the output names it and no input does.
pub(super) fn is_early(uses: u8) -> bool {
    uses & BOUND != 0 || uses & (INPUT | OUTPUT) == OUTPUT
}

/// Marks the item parameter a region names `depth` function binders
/// inside the item.
pub(super) fn mark_region(region: Region, depth: u32, class: u8, uses: &mut [u8]) {
    if let Some((d, index)) = region.as_bound()
        && d == depth
        && let Some(slot) = uses.get_mut(index as usize)
    {
        *slot |= class;
    }
}

impl Cx<'_> {
    /// The lifetime parameter definitions of a generics list, unnumbered;
    /// a type or const parameter is outside the profile.
    pub fn lifetime_params(&self, file: u32, generics: ListId) -> TResult<Vec<(u32, u32)>> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut lifetimes = Vec::new();
        for &raw in ast.list(generics) {
            let Some(generic) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            let def = self
                .def_at
                .get(&crate::names::node_key(file, generic.index()))
                .copied();
            match (ast.node(generic).kind, def) {
                (Kind::Generic(id), Some(def)) if ast.generic(id).kind == GenericKind::Lifetime => {
                    lifetimes.push((def, NONE));
                }
                // Type and const parameters are declared separately.
                (Kind::Generic(_), Some(def)) if self.out.param_terms.contains_key(&def) => {}
                _ => return Err(self.error(file, generic, UNSUPPORTED)),
            }
        }
        Ok(lifetimes)
    }

    /// The outlives predicates of an item's lifetime bounds and
    /// where-clauses, in source order, lowered in its declaration frame.
    pub fn item_predicates(
        &mut self,
        lower: &mut Lower<'_>,
        item: &crate::syntax::Item,
    ) -> TResult<Vec<Predicate>> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let mut predicates = Vec::new();
        for &raw in ast.list(item.generics) {
            let Kind::Generic(id) = ast.node(NodeId::from_index(raw)).kind else {
                continue;
            };
            let generic = *ast.generic(id);
            let def = self.def_at.get(&crate::names::node_key(file, raw)).copied();
            // A type parameter's inline lifetime bounds are type
            // predicates.
            if let Some(&term) = def.and_then(|def| self.out.param_terms.get(&def))
                && matches!(self.out.types.kind(term), TyKind::Param { .. })
            {
                for &bound in ast.list(generic.bounds) {
                    if self.is_trait_bound(file, NodeId::from_index(bound)) {
                        self.constraint_outlives(
                            lower,
                            term,
                            NodeId::from_index(bound),
                            &mut predicates,
                        );
                        continue;
                    }
                    // An argument-position `impl` type's parameter.
                    if matches!(
                        ast.node(NodeId::from_index(bound)).kind,
                        Kind::PreciseCapture(_)
                    ) && ast.has_impl_params()
                        && ast.impl_param_source(NodeId::from_index(raw)).is_some()
                    {
                        return Err(self.error(
                            file,
                            NodeId::from_index(bound),
                            super::opaque::APIT_CAPTURE,
                        ));
                    }
                    let bound = self.bound_region(lower, NodeId::from_index(bound))?;
                    predicates.push(Predicate {
                        subject: Subject::Type(term),
                        bound,
                    });
                }
                continue;
            }
            let Some(subject) = def.and_then(|def| lower.declared_region(def)) else {
                continue;
            };
            for &bound in ast.list(generic.bounds) {
                let bound = self.bound_region(lower, NodeId::from_index(bound))?;
                predicates.push(Predicate {
                    subject: Subject::Region(subject),
                    bound,
                });
            }
        }
        for &raw in ast.list(item.where_clause) {
            let node = NodeId::from_index(raw);
            let ast = &self.k.files[file as usize].ast;
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = ast.node(node).kind
            else {
                return Err(self.error(file, node, UNSUPPORTED));
            };
            // A where-clause binder's lifetimes are the predicate's own
            // ([`super::quantified`]).
            if has_binder && !self.quantifiers {
                return Err(self.error(file, node, UNSUPPORTED));
            }
            let opened =
                has_binder.then(|| (self.binder_lifetimes(file, binders), lower.frame_depth()));
            let outer = match opened {
                Some(q) => lower.quantifier.replace(q),
                None => lower.quantifier.take(),
            };
            // What a trait's supertraits constrain it implies
            // ([`Cx::trait_constraints`]).
            let supertraits = matches!(item.kind, ItemKind::Trait { .. })
                && (self.reference(file, subject, Ns::Type))
                    .is_some_and(|d| self.k.defs[d as usize].kind == DefKind::SelfType);
            let subject = (subject, supertraits);
            let done = self.where_predicates(lower, subject, bounds, &mut predicates);
            lower.quantifier = outer;
            done?;
        }
        Ok(predicates)
    }

    /// The outlives predicates of where-clause `subject: bounds`, but for
    /// the constraints of a trait's `supertraits`.
    fn where_predicates(
        &mut self,
        lower: &mut Lower<'_>,
        (subject, supertraits): (NodeId, bool),
        bounds: crate::syntax::ListId,
        predicates: &mut Vec<Predicate>,
    ) -> TResult<()> {
        let file = lower.file;
        {
            let ast = &self.k.files[file as usize].ast;
            let bounds: Vec<u32> = ast.list(bounds).to_vec();
            // Trait bounds are the parameters' built-in capabilities,
            // recorded when the parameters are declared, but for the
            // lifetime bounds of their associated item constraints.
            let (traits, bounds): (Vec<u32>, Vec<u32>) = bounds
                .into_iter()
                .partition(|&b| self.is_trait_bound(file, NodeId::from_index(b)));
            let constrained = |&b: &u32| self.constrains_lifetime(file, NodeId::from_index(b));
            if !supertraits
                && traits.iter().any(constrained)
                && let Ok(t) = self.lower(lower, subject)
                && let Some(t) = t.as_canon()
            {
                for b in traits {
                    self.constraint_outlives(lower, t, NodeId::from_index(b), predicates);
                }
            }
            if bounds.is_empty() {
                return Ok(());
            }
            let subject = if self.is_lifetime(file, subject) {
                Subject::Region(self.region(lower, subject, Some(subject))?)
            } else {
                // A quantified clause's subject is lowered canonically
                // in the semantic view.
                let canonical = self.semantics && lower.quantifier.is_some();
                let outer = std::mem::replace(&mut lower.canonical, canonical);
                let t = self.lower(lower, subject);
                lower.canonical = outer;
                let t = t?.as_canon().expect("declaration types are canonical");
                // The semantic view lists an outlives clause on any type
                // subject (`where u8: 'a`, `(u8, T): 'a`), as the
                // reference does.
                if self.semantics {
                    self.out
                        .semantic
                        .outlives_at
                        .insert(super::node_key(file, subject.index()), t);
                }
                Subject::Type(if canonical { self.env_subject(t) } else { t })
            };
            for bound in bounds {
                let bound = self.bound_region(lower, NodeId::from_index(bound))?;
                predicates.push(Predicate { subject, bound });
            }
        }
        Ok(())
    }

    /// The outlives predicates of a trait's or impl's header frame: its
    /// lifetime bounds and where-clauses, and a trait's lifetime
    /// supertraits as predicates of `Self` (`self_term`). Lowering
    /// failures are reported where the header is checked.
    pub(super) fn frame_predicates(
        &mut self,
        frame: &super::drops::ImplFrame,
        self_term: Option<TyId>,
    ) -> Vec<Predicate> {
        let file = self.k.defs[frame.self_def as usize].file;
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(frame.lifetimes.clone());
        let mut predicates = self
            .item_predicates(&mut lower, &frame.item)
            .unwrap_or_default();
        if let (Some(term), ItemKind::Trait { bounds, .. }) = (self_term, frame.item.kind) {
            let bounds: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            for raw in bounds {
                let node = NodeId::from_index(raw);
                if self.is_trait_bound(file, node) {
                    continue;
                }
                if let Ok(bound) = self.bound_region(&mut lower, node) {
                    predicates.push(Predicate {
                        subject: Subject::Type(term),
                        bound,
                    });
                }
            }
        }
        predicates
    }

    /// Whether a bound names a trait rather than a lifetime.
    pub(super) fn is_trait_bound(&self, file: u32, bound: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        match ast.node(bound).kind {
            Kind::Bound { value, .. } => !self.is_lifetime(file, value),
            _ => false,
        }
    }

    /// The region of a lifetime bound; a trait bound is outside the
    /// profile.
    pub(super) fn bound_region(&mut self, lower: &mut Lower<'_>, bound: NodeId) -> TResult<Region> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        match ast.node(bound).kind {
            Kind::Bound {
                maybe: false,
                has_binder: false,
                value,
                ..
            } if self.is_lifetime(file, value) => self.region(lower, value, Some(value)),
            _ => Err(self.error(file, bound, UNSUPPORTED)),
        }
    }

    /// Whether every bound of `bounds` is a lifetime.
    pub(super) fn lifetimes_only(&self, file: u32, bounds: ListId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        ast.list(bounds)
            .iter()
            .all(|&raw| match ast.node(NodeId::from_index(raw)).kind {
                Kind::Bound { value, .. } => self.is_lifetime(file, value),
                // A `use<..>` bound names no trait either.
                kind => matches!(kind, Kind::PreciseCapture(_)),
            })
    }

    /// Whether a node is lifetime syntax (`'a`, `'static`, `'_`).
    pub(super) fn is_lifetime(&self, file: u32, node: NodeId) -> bool {
        let text = &self.k.files[file as usize].text;
        matches!(self.k.files[file as usize].ast.node(node).kind, Kind::Name)
            && text[self.span(file, node).range()].starts_with('\'')
    }

    /// Which of the first `count` item lifetimes `ty` names (a
    /// where-clause's view: projections' arguments included).
    pub(super) fn named_lifetimes(&self, ty: TyId, count: u32) -> Vec<bool> {
        let mut uses = vec![0u8; count as usize];
        self.mark_parameters(ty, BOUND, &mut uses);
        uses.into_iter().map(|u| u != 0).collect()
    }

    /// Marks the item parameters `ty` names outside its function pointers'
    /// own binders with `class`.
    pub(super) fn mark_parameters(&self, ty: TyId, class: u8, uses: &mut [u8]) {
        let types = &self.out.types;
        let mut stack = vec![(ty, 0u32)];
        while let Some((ty, depth)) = stack.pop() {
            match types.kind(ty) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    mark_region(region, depth, class, uses);
                    stack.push((referent, depth));
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().map(|&p| (p, depth + 1)));
                    stack.push((result, depth + 1));
                }
                TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push((elem, depth)),
                TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
                TyKind::Adt { args, targs, .. } => {
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), depth, class, uses);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
                }
                TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
                // The output and a where-clause name a projection's
                // lifetimes (rustc's `AllCollector`;
                // `method-lifetime-omitted`: `-> Self::Out<'a, 'b>` makes
                // both early, `method-where-not-use`: `where
                // Self::Out<'a>: Copy` makes `'a` early).
                TyKind::Projection { args, targs, .. } if class == OUTPUT || class == BOUND => {
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), depth, class, uses);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
                }
                // The output names an opaque result's captured lifetimes
                // (rustc's `AllCollector`: an edition-2024 `impl Trait`
                // without `use<..>` captures every lifetime in scope, so
                // `fn f<'a>(x: &'static u8) -> impl Copy` makes `'a` early;
                // `use<'a>` names `'a`).
                TyKind::Opaque { args, .. } if class == OUTPUT => {
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), depth, class, uses);
                    }
                }
                // A trait object names its lifetime bound and, under its
                // binder, its principal's lifetimes.
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                } => {
                    mark_region(region, depth, class, uses);
                    let inner = depth + types.object_level(types.list(shape));
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), inner, class, uses);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
                }
                // A projection constrains none of its lifetimes (rustc's
                // `ConstrainedCollector` skips projections).
                TyKind::Never
                | TyKind::Foreign { .. }
                | TyKind::Prim(_)
                | TyKind::FnItem { .. }
                | TyKind::Param { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. }
                | TyKind::Projection { .. }
                | TyKind::Opaque { .. }
                | TyKind::Closure { .. } => {}
            }
        }
    }

    /// Records an item's lifetime parameters and predicates when it has
    /// any.
    pub(super) fn record_generics(
        &mut self,
        def: u32,
        params: impl Iterator<Item = LifetimeParam>,
        predicates: Vec<Predicate>,
    ) {
        let out = &mut self.out;
        let first = out.lifetimes.len() as u32;
        out.lifetimes.extend(params);
        let preds = out.predicates.len() as u32;
        out.predicates.extend(predicates);
        let params = out.generics.get(&def).map_or((0, 0), |g| g.params);
        let generics = Generics {
            lifetimes: (first, out.lifetimes.len() as u32),
            outer: 0,
            predicates: (preds, out.predicates.len() as u32),
            variances: (0, 0),
            params,
        };
        if generics.lifetimes.0 != generics.lifetimes.1
            || generics.predicates.0 != generics.predicates.1
            || params.0 != params.1
        {
            out.generics.insert(def, generics);
        }
    }
}
