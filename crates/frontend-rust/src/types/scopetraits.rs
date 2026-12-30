//! The traits whose methods a scope can call by name.

use std::sync::Arc;

use super::Cx;
use super::solve::ScopeSet;
use crate::names::{FxMap, NONE, Ns, ScopeKind};

impl Cx<'_> {
    /// The source traits visible from `scope`: its bindings and its
    /// enclosing scopes' up to the module, and `_` imports. Memoized per
    /// scope, so nested scopes share their parents' sets.
    pub fn traits_in_scope(&mut self, scope: u32) -> Arc<ScopeSet> {
        if let Some(found) = self.scope_traits.get(&scope) {
            return found.clone();
        }
        let k = self.k;
        let mut chain = Vec::new();
        let mut s = scope;
        while s != NONE && (s as usize) < k.scopes.len() {
            if self.scope_traits.contains_key(&s) {
                break;
            }
            chain.push(s);
            if k.scopes[s as usize].kind == ScopeKind::Module {
                s = NONE;
                break;
            }
            s = k.scopes[s as usize].parent;
        }
        let mut inherited: Arc<ScopeSet> = match s {
            NONE => {
                let module = chain.last().map_or(NONE, |&m| k.scopes[m as usize].module);
                Arc::new(self.prelude_traits(module))
            }
            s => self.scope_traits.get(&s).cloned().unwrap_or_default(),
        };
        for &s in chain.iter().rev() {
            let own = self.scope_own_traits(s);
            if own.iter().any(|t| !inherited.pos.contains_key(t)) {
                let mut set = ScopeSet {
                    list: inherited.list.clone(),
                    pos: inherited.pos.clone(),
                };
                for t in own {
                    set.add(t);
                }
                inherited = Arc::new(set);
            }
            self.scope_traits.insert(s, inherited.clone());
        }
        inherited
    }

    /// The traits a scope binds itself (type namespace) or imports as `_`.
    fn scope_own_traits(&mut self, s: u32) -> Vec<u32> {
        let k = self.k;
        let mut out = ScopeSet::default();
        if let Some(&(first, _)) = k.scope_bindings.get(s as usize) {
            let mut at = first;
            while at != NONE {
                let b = &k.bindings[at as usize];
                if b.ns == Ns::Type && self.is_user_trait(b.def) {
                    out.add(b.def);
                }
                at = k.binding_next[at as usize];
            }
        }
        self.lazy_glob_traits_of(s, &mut out);
        // A procedural macro's def-site traits and trait imports are in
        // scope for every method call, as rustc's `traits_in_module`
        // takes a module's traits without hygiene.
        for (b, _) in k.def_site_bindings_of(s) {
            if b.ns == Ns::Type && self.is_user_trait(b.def) {
                out.add(b.def);
            }
        }
        if self.underscore_traits.is_none() {
            let mut by_scope: FxMap<u32, Vec<u32>> = FxMap::default();
            for &(scope, def, _) in &k.underscore_imports {
                by_scope.entry(scope).or_default().push(def);
            }
            self.underscore_traits = Some(by_scope);
        }
        let underscore = self.underscore_traits.as_ref().and_then(|m| m.get(&s));
        for &def in underscore.map_or(&[][..], Vec::as_slice) {
            if self.is_user_trait(def) {
                out.add(def);
            }
        }
        out.list
    }

    /// Adds the traits that globs of scope `s` bring whose names are looked up
    /// on demand ([`crate::names::Crate::lazy_globs`]).
    fn lazy_glob_traits_of(&mut self, s: u32, out: &mut ScopeSet) {
        let k = self.k;
        if !k.has_lazy_globs(s) {
            return;
        }
        let Some(globs) = k.lazy_globs.get(&s) else {
            return;
        };
        let has_direct_type = (k.scopes[s as usize].ns_mask & (1u8 << (Ns::Type as u8))) != 0;
        let multi = globs.len() > 1;
        for g in globs {
            let source = g.source;
            if !self.lazy_glob_traits.contains_key(&source) {
                let mut list = Vec::new();
                for b in k.each_binding(source) {
                    if b.ns == Ns::Type
                        && b.access == crate::names::PUBLIC
                        && !k.defs[b.def as usize].kind.is_local()
                        && self.is_user_trait(b.def)
                    {
                        list.push((b.name, b.def));
                    }
                }
                self.lazy_glob_traits.insert(source, list);
            }
            let traits = &self.lazy_glob_traits[&source];
            for &(name, def) in traits {
                if has_direct_type
                    && k.binding_index
                        .get(&k.bindings, crate::names::binding_key(s, Ns::Type, name))
                        .is_some()
                {
                    continue;
                }
                if multi
                    && !k
                        .lazy_glob_binding(s, Ns::Type, name)
                        .is_some_and(|b| b.def == def)
                {
                    continue;
                }
                out.add(def);
            }
        }
    }
}
