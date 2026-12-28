//! `aligned_fields_in_packed`, deny by default: a `repr(C, packed)` struct or
//! union that holds a `repr(C, align(N))` one by value, itself or inside
//! others of `repr(C)`. C compilers lay such a type out differently; here,
//! as in rustc, it has GCC's layout, whose packing bounds the alignment.

use super::{LResult, Lint, LintError, Linter};
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::Typed;
use crate::types::ty::TyKind;

const MESSAGE: &str = "packed type cannot transitively contain a `#[repr(align)]` type";

/// Reports each type of the crate that has the lint, in definition order.
pub fn check(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let k = linter.k;
    let mut found = Vec::new();
    for (at, adt) in (0..).zip(&typed.adts.adts) {
        // The definition, not one of its instances.
        if adt.repr.packed != 0
            && adt.repr.c
            && let TyKind::Adt { def, .. } = typed.types.kind(adt.ty)
            && typed.adts.of_def.get(&def) == Some(&at)
            && k.defs[def as usize].file != NONE
            && typed.adts.reaches_aligned(&typed.types, def)
        {
            found.push(def);
        }
    }
    found.sort_unstable();
    for def in found {
        let d = k.defs[def as usize];
        let node = NodeId::from_index(d.node);
        let offset = k.files[d.file as usize].ast.node(node).span.lo;
        let levels = linter.levels(def)?;
        let error = LintError::new(d.file, offset, MESSAGE);
        linter.report(&levels, Lint::AlignedFieldsInPacked, error)?;
    }
    Ok(())
}
