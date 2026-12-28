//! The convention `extern "custom"`: a function that keeps to none a
//! compiler knows. Assembly calls it and defines it, so a declaration is
//! foreign or naked, and says nothing but its name: it is `unsafe` and
//! has the type `fn()`.

use super::foreign::Callable;
use super::ty::Conv;
use super::{Cx, TResult};
use crate::syntax::{Ast, FnSig, FnType, Kind, ListId, NodeId, Safety, TyFlavor};

const SAFE: &str = "functions with the \"custom\" ABI must be unsafe";
const FOREIGN_SAFE: &str = "foreign functions with the \"custom\" ABI cannot be safe";
const ASYNC: &str = "functions with the \"custom\" ABI cannot be `async`";
const SIGNATURE: &str = "invalid signature for `extern \"custom\"` function";
pub const NOT_NAKED: &str = "an `extern \"custom\"` function can only be declared externally or \
     defined via naked functions";
pub const CALLED: &str = "functions with the \"custom\" ABI cannot be called";

impl Cx<'_> {
    /// Checks the declaration `sig` at `node` of a function that is
    /// `callable`, `foreign` when an external block declares it.
    pub(super) fn check_custom(
        &self,
        (file, node): (u32, NodeId),
        sig: FnSig,
        callable: Callable,
        foreign: bool,
    ) -> TResult<Callable> {
        if callable.c_abi != Conv::Custom {
            return Ok(callable);
        }
        let problem = match sig.safety {
            Safety::Unsafe => None,
            Safety::Safe if foreign => Some(FOREIGN_SAFE),
            _ if foreign => None,
            _ => Some(SAFE),
        };
        match problem.or(sig.is_async.then_some(ASYNC)) {
            Some(message) => Err(self.error(file, node, message)),
            None => (self.custom_signature(file, (sig.params, sig.result))).map(|()| callable),
        }
    }

    /// Checks function pointer type `pointer` at `node` of convention
    /// `conv`.
    pub(super) fn check_custom_pointer(
        &self,
        (file, node): (u32, NodeId),
        pointer: FnType,
        conv: Conv,
    ) -> TResult<()> {
        match conv {
            Conv::Custom if !pointer.is_unsafe => Err(self.error(file, node, SAFE)),
            Conv::Custom => self.custom_signature(file, (pointer.params, pointer.result)),
            _ => Ok(()),
        }
    }

    /// Checks that a signature has no parameters and returns nothing or
    /// a `()` that is written so.
    fn custom_signature(
        &self,
        file: u32,
        (params, result): (ListId, Option<NodeId>),
    ) -> TResult<()> {
        let ast = &self.k.files[file as usize].ast;
        let first = ast.list(params).first().map(|&raw| NodeId::from_index(raw));
        match first.or(result.filter(|&result| !is_unit(ast, result))) {
            Some(at) => Err(self.error(file, at, SIGNATURE)),
            None => Ok(()),
        }
    }
}

/// Whether type `node` is written `()`.
fn is_unit(ast: &Ast, node: NodeId) -> bool {
    matches!(
        ast.node(node).kind,
        Kind::Type { flavor: TyFlavor::Tuple, children } if ast.list(children).is_empty()
    )
}
