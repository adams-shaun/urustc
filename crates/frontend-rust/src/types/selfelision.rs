//! The lifetime that a method's typed receiver gives its elided output
//! lifetimes (rustc's `find_lifetime_for_self`): that of the reference in
//! `self: &Rc<Self>` or `self: Pin<&mut Self>` to something that names `Self`,
//! whatever the other parameters name. The type is taken as it is written.
//! The path of an impl's struct, enum or union is `Self` too, but an alias of
//! it is not. A receiver without such a reference (`self: Box<Held<'a>>`)
//! gives none and leaves the output to the other parameters.

use super::Cx;
use super::elab::{Elision, Lower, RegionAt};
use super::ty::{Region, TyKind};
use crate::names::{DefKind, Ns};
use crate::syntax::{ItemKind, Kind, NodeId, TyFlavor};

impl Cx<'_> {
    /// Ends the receiver written `node` of a method of impl or trait
    /// `self_def`, once it is lowered.
    pub(super) fn end_typed_receiver(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        self_def: u32,
    ) {
        let innermost = lower.frames.len() as u32 - 1;
        let mut references = Vec::new();
        let own = self.written_target(self_def);
        self.holds_self((lower.file, node), own, &mut references);
        let mut found = Vec::new();
        for reference in references {
            let lowered = lower.nodes.iter().rfind(|n| n.0 == reference.index());
            let kind = lowered.and_then(|n| n.1.as_canon());
            let region = match kind.map(|ty| self.out.types.kind(ty)) {
                Some(TyKind::Reference { region, .. }) => region,
                _ => continue,
            };
            if !found.contains(&region) {
                found.push(region);
            }
        }
        let frame = lower.frames.last_mut().expect("a signature frame");
        frame.candidates = None;
        frame.elision = match found[..] {
            [] => Elision::None,
            [Region::STATIC] => Elision::Receiver(RegionAt::Static),
            [region] => match region.as_bound() {
                Some((depth, index)) if depth <= innermost => {
                    Elision::Receiver(RegionAt::Bound(innermost - depth, index))
                }
                _ => Elision::Error,
            },
            _ => Elision::Error,
        };
    }

    /// Whether type `node` names `Self`, or the impl's target `own`, somewhere.
    /// Adds the references in it that hold it to `found`.
    fn holds_self(
        &self,
        (file, node): (u32, NodeId),
        own: Option<u32>,
        found: &mut Vec<NodeId>,
    ) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let named = self.reference(file, node, Ns::Type);
        let mut holds = named.is_some_and(|def| {
            Some(def) == own || self.k.defs[def as usize].kind == DefKind::SelfType
        });
        let mut parts = Vec::new();
        let mut refers = false;
        match ast.node(node).kind {
            Kind::Group(inner) => parts.push(inner.index()),
            Kind::Type { flavor, children } => {
                refers = matches!(flavor, TyFlavor::Ref | TyFlavor::RefMut);
                // An array's length is an expression.
                let types = match flavor {
                    TyFlavor::Array => 1,
                    _ => usize::MAX,
                };
                parts.extend(ast.list(children).iter().take(types));
            }
            Kind::Path { segments, .. } => parts.extend_from_slice(ast.list(segments)),
            Kind::Applied { args, .. } => parts.extend_from_slice(ast.list(args)),
            Kind::Qualified {
                ty,
                trait_path,
                rest,
            } => {
                let trait_path = trait_path.map(NodeId::index);
                parts.extend([ty.index(), rest.index()].into_iter().chain(trait_path));
            }
            _ => {}
        }
        for part in parts {
            holds |= self.holds_self((file, NodeId::from_index(part)), own, found);
        }
        if refers && holds {
            found.push(node);
        }
        holds
    }

    /// The definition that the target of impl `self_def` names, if it is no
    /// alias.
    fn written_target(&self, self_def: u32) -> Option<u32> {
        let (file, _, item) = self.item_of(self_def);
        let ItemKind::Impl { ty, .. } = item.kind else {
            return None;
        };
        self.reference(file, ty, Ns::Type).filter(|&def| {
            matches!(
                self.k.defs[def as usize].kind,
                DefKind::Struct | DefKind::Enum | DefKind::Primitive
            )
        })
    }
}
