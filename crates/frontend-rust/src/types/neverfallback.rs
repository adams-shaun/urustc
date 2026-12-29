//! `never_type_fallback_flowing_into_unsafe`: the type of an expression that
//! only a diverging one decides is `!`, and an unsafe operation on it may
//! make a value of `!`, which has none (`if done { return } else { unsafe {
//! zeroed() } }`). Reported before the defaults apply, in the bodies that
//! have such a type.

use super::body::{Body, PFact};
use super::infer::{T, View};
use super::{SiteLint, TResult};
use crate::names::FxMap;
use crate::names::walk::children;
use crate::syntax::{BlockFlavor, Kind, NodeId, UnOp};

const CALL: &str = "never type fallback affects this call to an `unsafe` function";
const METHOD: &str = "never type fallback affects this call to an `unsafe` method";
const PATH: &str = "never type fallback affects this `unsafe` function";
const FIELD: &str = "never type fallback affects this union access";
const DEREF: &str = "never type fallback affects this raw pointer dereference";

impl Body<'_, '_> {
    /// Reports the first unsafe operation on each type that is about to
    /// become `!`, in the crate that a rustc command line compiles.
    pub(super) fn never_flows_into_unsafe(&mut self) -> TResult<()> {
        let mut open = self.inf.open_diverging();
        if open.is_empty() || !self.cx.is_command_line_file(self.file) {
            return Ok(());
        }
        let types: FxMap<u32, T> = self.nodes.iter().copied().collect();
        let methods = self
            .facts
            .iter()
            .filter_map(|&(node, ref fact)| match fact {
                &PFact::Method { callee, .. } => Some((node, callee)),
                _ => None,
            });
        let methods: FxMap<u32, T> = methods.collect();
        let (mut stack, mut below) = (vec![self.root], Vec::new());
        while let Some(node) = stack.pop() {
            let at = node.index();
            let mut found = Vec::new();
            let message = match self.ast.node(node).kind {
                // Another body, which rustc does not look into here.
                Kind::Closure { .. } | Kind::ConstClosure(_) => continue,
                Kind::Block { flavor, .. }
                    if !matches!(
                        flavor,
                        BlockFlavor::Plain | BlockFlavor::Unsafe | BlockFlavor::Label
                    ) =>
                {
                    continue;
                }
                Kind::MethodCall(_) => {
                    self.unsafe_arguments(methods.get(&at), &mut found, false);
                    METHOD
                }
                Kind::Call { callee, .. } => {
                    let callee = self.ungroup(callee);
                    self.unsafe_arguments(types.get(&callee.index()), &mut found, true);
                    CALL
                }
                Kind::Path { .. } | Kind::Name => {
                    self.unsafe_arguments(types.get(&at), &mut found, false);
                    PATH
                }
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => {
                    let pointer = types.get(&self.ungroup(operand).index()).copied();
                    if let Some(View::Pointer(_, pointee)) = pointer.map(|t| self.view(t)) {
                        self.unbound_vars(pointee, &mut found);
                    }
                    DEREF
                }
                Kind::Field { value: base, .. } => {
                    let base = types.get(&self.ungroup(base).index()).copied();
                    if let Some(View::Adt(def, _)) = base.map(|t| self.view(t))
                        && let Some(&adt) = self.cx.out.records.of_def.get(&def)
                        && self.cx.out.records.adts[adt as usize].is_union
                        && let Some(&field) = types.get(&at)
                    {
                        self.unbound_vars(field, &mut found);
                    }
                    FIELD
                }
                _ => "",
            };
            for var in found {
                let var = self.inf.var_t(var);
                let Some(root) = self.inf.var_root(var) else {
                    continue;
                };
                if let Some(met) = open.iter().position(|&open| open == root) {
                    open.swap_remove(met);
                    self.site_lint(node, SiteLint::NeverIntoUnsafe(message))?;
                }
            }
            if open.is_empty() {
                break;
            }
            children(self.ast, node, &mut below);
            stack.extend(below.drain(..).rev());
        }
        Ok(())
    }

    /// Pushes to `found` the open types among the arguments of `callee`, if
    /// it is an unsafe function, and with `result` those of its result.
    fn unsafe_arguments(&mut self, callee: Option<&T>, found: &mut Vec<u32>, result: bool) {
        let Some(&callee) = callee else {
            return;
        };
        let signature = match self.view(callee) {
            View::FnItem(_, signature, _) => signature,
            _ => callee,
        };
        let View::Function {
            is_unsafe: true,
            result: output,
            ..
        } = self.view(signature)
        else {
            return;
        };
        if signature != callee {
            self.unbound_vars(callee, found);
        }
        if result {
            self.unbound_vars(output, found);
        }
    }
}
