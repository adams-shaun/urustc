//! Normal forms of instance identities (release repair): an identity
//! substituted with an instance's arguments can close a projection its
//! template left rigid (`g::<T::Out>()` in `f::<u8>`); the closed
//! application is its normal form, so the use shares the instance of
//! `g::<u16>()` (the reference's;
//! `pending-projections/region-mapped-variant`).

use super::ident::Idents;
use super::rty::RTy;
use crate::names::FxMap;
use crate::types::Typed;
use crate::types::ty::{List, TyId, TyKind, Types};

impl Idents<'_> {
    /// Identity `ty` with each closed projection replaced by its normal
    /// form, which keeps the application's regions (a definition's
    /// lifetimes are the goal's); an application without one stays.
    pub fn normalized(&mut self, typed: &mut Typed, ty: RTy) -> RTy {
        if !self.rt.t.has_projections(ty) {
            return ty;
        }
        let mut memo = FxMap::default();
        self.normal_in(typed, ty, &mut memo)
    }

    fn normal_in(&mut self, typed: &mut Typed, ty: RTy, memo: &mut FxMap<RTy, RTy>) -> RTy {
        if !self.rt.t.has_projections(ty) {
            return ty;
        }
        if let Some(&done) = memo.get(&ty) {
            return done;
        }
        let mut list = |this: &mut Self, l: List| -> List {
            let items: Vec<RTy> = this.rt.list(l).to_vec();
            let items: Vec<RTy> = items
                .into_iter()
                .map(|t| this.normal_in(typed, t, memo))
                .collect();
            this.rt.t.intern_list(&items)
        };
        let kind = match self.rt.kind(ty) {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let targs = list(self, targs);
                let app = self.rt.t.intern(TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                });
                let out = match self.project(typed, app) {
                    Some(normal) => self.normal_in(typed, normal, memo),
                    None => app,
                };
                memo.insert(ty, out);
                return out;
            }
            TyKind::Tuple(items) => TyKind::Tuple(list(self, items)),
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args,
                targs: list(self, targs),
            },
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => TyKind::FnItem {
                def,
                sig,
                args,
                targs: list(self, targs),
            },
            TyKind::Closure { id, args, targs } => TyKind::Closure {
                id,
                args,
                targs: list(self, targs),
            },
            TyKind::Opaque { id, args, targs } => TyKind::Opaque {
                id,
                args,
                targs: list(self, targs),
            },
            // A pointer's or object's projections too (`g::<fn(T::Out)>()`,
            // `g::<dyn Dy<T::Out>>()` `rv_i*`).
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: list(self, params),
                result: self.normal_in(typed, result, memo),
            },
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => TyKind::Dynamic {
                shape,
                args,
                targs: list(self, targs),
                region,
            },
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region,
                referent: self.normal_in(typed, referent, memo),
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.normal_in(typed, pointee, memo),
            },
            TyKind::Slice(elem) => TyKind::Slice(self.normal_in(typed, elem, memo)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.normal_in(typed, elem, memo),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => {
                let elem = self.normal_in(typed, elem, memo);
                let out = self.rt.t.array_of(elem, len);
                memo.insert(ty, out);
                return out;
            }
            _ => return ty,
        };
        let out = self.rt.t.intern(kind);
        memo.insert(ty, out);
        out
    }

    /// The normal form of closed application `app` (the normalization
    /// keeping its regions), imported back; `None` when it stays a
    /// projection or holds what an identity cannot spell in type
    /// checking's table.
    fn project(&mut self, typed: &mut Typed, app: RTy) -> Option<RTy> {
        if self.rt.t.has_params(app) {
            return None;
        }
        let goal = export(&self.rt.t, &mut typed.types, app)?;
        let normal = typed.normalize_kept(goal, None);
        if matches!(typed.types.kind(normal), TyKind::Projection { .. }) {
            return None;
        }
        Some(self.rt.import_same(&typed.types, normal))
    }
}

/// Identity `ty` (read from `from`, an identity table) interned in `to`
/// with its regions as they are; `None` for a kind whose parts are
/// table-specific or that an identity does not spell as type checking
/// does (function items, closures, objects, opaque types, patterns).
fn export(from: &Types, to: &mut Types, ty: TyId) -> Option<TyId> {
    let list = |to: &mut Types, l: List| -> Option<List> {
        let items: Option<Vec<TyId>> = from.list(l).iter().map(|&t| export(from, to, t)).collect();
        Some(to.intern_list(&items?))
    };
    let kind = match from.kind(ty) {
        k @ (TyKind::Never | TyKind::Prim(_) | TyKind::Foreign { .. }) => k,
        TyKind::Tuple(items) => {
            let items: Option<Vec<TyId>> = from
                .list(items)
                .iter()
                .map(|&t| export(from, to, t))
                .collect();
            return Some(to.tuple(&items?));
        }
        TyKind::Adt { def, args, targs } => TyKind::Adt {
            def,
            args: to.intern_list(from.list(args)),
            targs: list(to, targs)?,
        },
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } => TyKind::Projection {
            def,
            owner,
            args: to.intern_list(from.list(args)),
            targs: list(to, targs)?,
        },
        TyKind::Reference {
            mutable,
            region,
            referent,
        } => TyKind::Reference {
            mutable,
            region,
            referent: export(from, to, referent)?,
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: export(from, to, pointee)?,
        },
        TyKind::Slice(elem) => TyKind::Slice(export(from, to, elem)?),
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: export(from, to, elem)?,
            len_lo,
            len_hi,
        },
        TyKind::ArrayN { elem, len } => {
            let elem = export(from, to, elem)?;
            let len = export(from, to, len)?;
            return Some(to.array_of(elem, len));
        }
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => {
            let binders = to.binder_from(from, binders);
            let params: Option<Vec<TyId>> = from
                .list(params)
                .iter()
                .map(|&t| export(from, to, t))
                .collect();
            let result = export(from, to, result)?;
            return Some(to.function_abi(binders, &params?, result, is_unsafe, c_abi));
        }
        TyKind::ConstValue { ty, value } => {
            let ty = export(from, to, ty)?;
            return Some(to.const_value(ty, from.value(value)));
        }
        _ => return None,
    };
    Some(to.intern(kind))
}

#[cfg(test)]
mod tests {
    use super::export;
    use crate::types::ty::{self, Binders, Region, TyKind, Types};

    #[test]
    fn export_remaps_higher_ranked_fn_binders_and_const_value() {
        let mut from = Types::new();
        from.keep_erased();
        // Intern extra lists first so the erased binder's list ID is well past
        // the end of a fresh destination `Types` table.
        for i in 0..8u32 {
            let _ = from.intern_list(&[i, i + 1, i + 2]);
        }
        let bound_ref = from.intern(TyKind::Reference {
            mutable: false,
            region: Region::bound(0, 0),
            referent: ty::U8,
        });
        let fn_ty = from.function(Binders::declared(1), &[bound_ref], bound_ref, false);
        let erased_fn = from.erase_regions(fn_ty);
        let const_ty = from.const_value(ty::USIZE, 42);

        let mut to = Types::new();
        let exported_fn = export(&from, &mut to, erased_fn).expect("function exports");
        let TyKind::Function {
            binders,
            params,
            result,
            ..
        } = to.kind(exported_fn)
        else {
            panic!("expected function type");
        };
        let TyKind::Function {
            binders: orig_binders,
            ..
        } = from.kind(erased_fn)
        else {
            panic!("expected erased function type");
        };
        assert_eq!(to.binder_count(binders), 1);
        assert_eq!(to.binder_words(binders), from.binder_words(orig_binders));
        assert_eq!(to.list(params).len(), 1);
        assert_eq!(result, to.list(params)[0]);

        let exported_const = export(&from, &mut to, const_ty).expect("const value exports");
        let TyKind::ConstValue { ty, value } = to.kind(exported_const) else {
            panic!("expected const value type");
        };
        assert_eq!((ty, to.value(value)), (ty::USIZE, 42));
    }
}
