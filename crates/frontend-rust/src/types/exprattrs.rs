//! The attributes of an expression that the syntax around it needs.

use super::body::Body;
use super::{TResult, TypeError};
use crate::syntax::{Kind, ListId, NodeId};

const CFG_POSITION: &str = "`cfg` is not supported in this position";
const ON_EXPRESSION: (&str, &str) = (
    "stmt_expr_attributes",
    "attributes on expressions are experimental",
);

impl Body<'_, '_> {
    /// Rejects a `cfg` on expression `node`, which stands where the syntax
    /// needs one, whether its predicate holds or not. For a rustc command
    /// line any attribute there needs a feature, which only the first one's
    /// macro can allow instead of the crate.
    pub(super) fn required(&self, node: NodeId) -> TResult<()> {
        if self.optional == node.index() || self.ast.is_attributed_arg(node) {
            return Ok(());
        }
        let source = &self.cx.k.files[self.file as usize];
        let (feature, message) = ON_EXPRESSION;
        if self.cx.expansion.config.session.is_some()
            && !self.cx.requests(self.file, feature)
            && let Kind::Attributed { first, .. } = self.ast.node(node).kind
        {
            let first = self.ast.attr_captures()[first as usize].first;
            let at = self.ast.attr_forest().node(first).span.lo;
            if !(self.cx.expansion).allows_internal(self.file, at, feature)
                && !self.expands_freely(node)
            {
                return Err(TypeError::new(self.file, at, message));
            }
        }
        let effects = (self.cx.expansion).attr_effects(self.ast, &source.text, self.file, node);
        let forest = self.ast.attr_forest();
        let cfg = effects.iter().flatten().find(|effect| {
            matches!(effect.attr.kind, crate::attr::AttrKind::Normal(item)
                if item.path.is_word(forest, &source.text, "cfg"))
        });
        match cfg {
            Some(effect) => Err(TypeError::new(self.file, effect.attr.span.lo, CFG_POSITION)),
            None => Ok(()),
        }
    }

    /// Whether attributed expression `node` is what a macro call in a list
    /// or before a `.` returned, which takes the call's node: rustc wants no
    /// feature for its attributes there.
    fn expands_freely(&self, node: NodeId) -> bool {
        let ast = self.ast;
        let lists = |list: ListId| ast.list(list).contains(&node.index());
        let mut calls = self.cx.expansion.invocations.iter();
        calls.any(|call| call.file == self.file && call.slot == node.index())
            && ast.nodes().iter().any(|user| match user.kind {
                Kind::Tuple(items) | Kind::Array(items) => lists(items),
                Kind::Call { args, .. } => lists(args),
                Kind::GenericMethodCall { receiver, args, .. } => receiver == node || lists(args),
                Kind::MethodCall(id) => {
                    let call = ast.method(id);
                    call.receiver == node || lists(call.args)
                }
                _ => false,
            })
    }
}
