//! The lints about calls of functions of the standard library and about the
//! raw pointers that a body makes, for the crate of a rustc command line.
//! rustc knows such a function by its `#[rustc_diagnostic_item]`, and so does
//! the library's metadata.
//!
//! - `undropped_manually_drops`, `dropping_references`, `dropping_copy_types`,
//!   `forgetting_references` and `forgetting_copy_types`: `drop`, `forget` or
//!   `drop_in_place` of a value for which it does nothing.
//! - `enum_intrinsics_non_enums`: `discriminant` or `variant_count` of a type
//!   that is no enum.
//! - `invalid_from_utf8` and `invalid_from_utf8_unchecked`: `from_utf8` of
//!   written bytes that are no UTF-8.
//! - `mutable_transmutes`: `transmute` of a `&T` to a `&mut T`.
//! - `deref_nullptr`: `*ptr::null()` or `*(0 as *const T)`.
//! - `invalid_null_arguments`: such a null pointer where the function takes
//!   none ([`super::nullargs`] has the rule of the other modes).
//! - `invalid_reference_casting`: a write, or a `&mut`, through a pointer made
//!   from a `&T`, and any access through one of a larger type than what the
//!   reference was made from.
//!
//! The labels of an `asm!` are [`super::asmlabels`]'.
//!
//! Each is found from the typed facts of the calls and casts, so a body
//! without one costs nothing. The last three follow a value through casts,
//! blocks and plain `let`s to where it comes from, as rustc's `peel_casts`
//! and `expr_or_init` do.

use super::nullargs::{peel_blocks, plain_lets, ungrouped};
use super::staticrefs::Finding;
use super::{Lint, Linter, asmlabels};
use crate::literal::Literal;
use crate::metadata::DIAGNOSTIC_ROLE;
use crate::names::walk::parents;
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::syntax::{Ast, BinOp, ItemKind, Kind, LitValue, Node, NodeId, UnOp};
use crate::types::ty::{List, TyId, TyKind};
use crate::types::{Fact, Typed};

const DROPPED_REFERENCE: &str =
    "calls to `std::mem::drop` with a reference instead of an owned value does nothing";
const DROPPED_COPY: &str =
    "calls to `std::mem::drop` with a value that implements `Copy` does nothing";
const FORGOTTEN_REFERENCE: &str =
    "calls to `std::mem::forget` with a reference instead of an owned value does nothing";
const FORGOTTEN_COPY: &str =
    "calls to `std::mem::forget` with a value that implements `Copy` does nothing";
const UNDROPPED: &str = "\
    calls to `std::mem::drop` with `std::mem::ManuallyDrop` instead of the inner value does \
    nothing";
const NO_DISCRIMINANT: &str =
    "the return value of `mem::discriminant` is unspecified when called with a non-enum type";
const NO_VARIANTS: &str =
    "the return value of `mem::variant_count` is unspecified when called with a non-enum type";
const NEVER_UTF8: &str = "calls to `from_utf8` with an invalid literal always return an error";
const NO_UTF8: &str =
    "calls to `from_utf8_unchecked` with an invalid literal are undefined behavior";
const TRANSMUTE: &str = "\
    transmuting &T to &mut T is undefined behavior, even if the reference is unused, \
    consider instead using an UnsafeCell";
const NULL_DEREF: &str = "dereferencing a null pointer";
const NULL_ARGUMENT: &str = "\
    calling this function with a null pointer is undefined behavior, even if the result of \
    the function is unused";
const UNIQUE_THROUGH: &str = "\
    casting `&T` to `&mut T` is undefined behavior, even if the reference is unused, \
    consider instead using an `UnsafeCell`";
const WRITE_THROUGH: &str =
    "assigning to `&T` is undefined behavior, consider using an `UnsafeCell`";
const BIGGER: &str = "\
    casting references to a bigger memory layout than the backing allocation is undefined \
    behavior, even if the reference is unused";

/// What the lints know of a library function.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Drop,
    DropInPlace,
    Forget,
    Discriminant,
    VariantCount,
    Utf8,
    Utf8Unchecked,
    /// `null` or `null_mut`.
    Null,
    /// Its first `nulls` arguments are pointers that may not be null, but to
    /// a type of no size and alignment 1 if `empty`, and it writes through
    /// the first if `writes`.
    Access {
        nulls: usize,
        empty: bool,
        writes: bool,
    },
    /// Gives its argument, a pointer or reference, another type.
    Cast,
    Transmute,
}

const fn access(nulls: usize, empty: bool, writes: bool) -> Role {
    Role::Access {
        nulls,
        empty,
        writes,
    }
}

const ROLES: [(&str, Role); 38] = [
    ("mem_drop", Role::Drop),
    ("ptr_drop_in_place", Role::DropInPlace),
    ("ptr_drop_in_place_self", Role::DropInPlace),
    ("mem_forget", Role::Forget),
    ("mem_discriminant", Role::Discriminant),
    ("mem_variant_count", Role::VariantCount),
    ("str_from_utf8", Role::Utf8),
    ("str_from_utf8_mut", Role::Utf8),
    ("str_from_utf8_unchecked", Role::Utf8Unchecked),
    ("str_from_utf8_unchecked_mut", Role::Utf8Unchecked),
    ("str_inherent_from_utf8", Role::Utf8),
    ("str_inherent_from_utf8_mut", Role::Utf8),
    ("str_inherent_from_utf8_unchecked", Role::Utf8Unchecked),
    ("str_inherent_from_utf8_unchecked_mut", Role::Utf8Unchecked),
    ("ptr_null", Role::Null),
    ("ptr_null_mut", Role::Null),
    ("ptr_read", access(1, true, false)),
    ("ptr_read_unaligned", access(1, true, false)),
    ("ptr_replace", access(1, true, false)),
    ("ptr_write", access(1, true, true)),
    ("ptr_write_bytes", access(1, true, false)),
    ("ptr_write_unaligned", access(1, true, true)),
    ("ptr_write_volatile", access(0, true, true)),
    ("slice_from_raw_parts", access(1, false, false)),
    ("slice_from_raw_parts_mut", access(1, false, false)),
    ("ptr_copy", access(2, true, false)),
    ("ptr_copy_nonoverlapping", access(2, true, false)),
    ("ptr_swap", access(2, true, false)),
    ("ptr_swap_nonoverlapping", access(2, true, false)),
    ("ptr_cast", Role::Cast),
    ("const_ptr_cast", Role::Cast),
    ("ptr_cast_mut", Role::Cast),
    ("ptr_cast_const", Role::Cast),
    ("ptr_from_ref", Role::Cast),
    ("unsafe_cell_raw_get", Role::Cast),
    ("transmute", Role::Transmute),
    ("ptr_const_is_null", Role::Cast),
    ("ptr_is_null", Role::Cast),
];

/// How a pointer is accessed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Shared,
    Unique,
    Write,
}

/// An access of what a pointer expression points to.
struct Site {
    /// The expression that the lint is about.
    node: NodeId,
    pointer: NodeId,
    access: Access,
}

/// The uses of these functions and pointers that a lint is about.
pub(super) fn collect(linter: &Linter<'_>, typed: &Typed) -> Vec<Finding> {
    let k = linter.k;
    let role = |&(name, role): &(&str, Role)| {
        let def = k.imported.source_role(DIAGNOSTIC_ROLE, name)?;
        Some((def, role))
    };
    let mut reader = Reader {
        k,
        typed,
        roles: ROLES.iter().filter_map(role).collect(),
        lets: FxMap::default(),
        parents: FxMap::default(),
        dereferenced: FxMap::default(),
        found: Vec::new(),
    };
    if linter.silent() {
        return Vec::new();
    }
    for &(key, fact) in &typed.facts {
        let (file, node) = ((key >> 32) as u32, NodeId::from_index(key as u32));
        match fact {
            Fact::Call { signature } => reader.call(file, node, signature),
            Fact::Method { callee, .. } => reader.method(file, node, callee),
            Fact::Asm { .. } => {
                let labels = asmlabels::find(linter, typed, file, node).into_iter();
                (reader.found).extend(labels.map(|(lint, at, message)| Finding {
                    key,
                    lint,
                    at,
                    message,
                }));
            }
            Fact::Cast { source, target, .. } => {
                if let Kind::Cast { value, .. } = reader.kind(file, node) {
                    if reader.is_zero(file, value) {
                        reader.null_at(file, node);
                    }
                    reader.step(file, node, source, target);
                }
            }
            _ => {}
        }
    }
    // (Two casts on a pointer's way lead to the same access.)
    let mut found = reader.found;
    found.sort_by_key(|f| (f.key, f.lint as u32, f.at));
    found.dedup();
    found
}

struct Reader<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    roles: FxMap<u32, Role>,
    /// Per file, its plain `let` bindings' initializers by pattern.
    lets: FxMap<u32, FxMap<u32, NodeId>>,
    /// The parent of each node in the items asked about, by file.
    parents: FxMap<u32, FxMap<u32, u32>>,
    /// Per file, the expressions that a `*` stands before, without the casts
    /// and parentheses around them.
    dereferenced: FxMap<u32, FxMap<u32, ()>>,
    found: Vec<Finding>,
}

impl<'a> Reader<'a> {
    fn ast(&self, file: u32) -> &'a Ast {
        &self.k.files[file as usize].ast
    }

    fn kind(&self, file: u32, node: NodeId) -> Kind {
        self.ast(file).node(node).kind
    }

    /// The type of expression `node` before any adjustment.
    fn ty(&self, file: u32, node: NodeId) -> Option<TyId> {
        let node = ungrouped(self.ast(file), node);
        let types = &self.typed.node_types[file as usize];
        types
            .get(node.index() as usize)
            .copied()
            .filter(|&t| t != NONE)
    }

    fn report(&mut self, file: u32, node: NodeId, lint: Lint, message: &'static str) {
        self.found.push(Finding {
            key: crate::names::node_key(file, node.index()),
            lint,
            at: self.ast(file).node(node).span.lo,
            message,
        });
    }

    /// The library function that call `node` names, with its type arguments,
    /// and the call's arguments.
    fn callee(&self, file: u32, node: NodeId) -> Option<(Role, &'a [TyId], &'a [u32])> {
        let ast = self.ast(file);
        let Kind::Call { callee, args } = ast.node(node).kind else {
            return None;
        };
        let callee = ungrouped(ast, callee);
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(self.ty(file, callee)?)
        else {
            return None;
        };
        let role = *self.roles.get(&def)?;
        // (The path names the function, not a local that holds it.)
        (self.typed.value_ref(file, callee))
            .is_none_or(|named| named == def)
            .then_some((role, self.typed.types.list(targs), ast.list(args)))
    }

    /// The library function that method call `node` calls, and its receiver.
    fn method_callee(&self, file: u32, node: NodeId) -> Option<(Role, NodeId)> {
        let ast = self.ast(file);
        let receiver = match ast.node(node).kind {
            Kind::MethodCall(id) => ast.method(id).receiver,
            Kind::GenericMethodCall { receiver, .. } => receiver,
            _ => return None,
        };
        let def = self.typed.method_callee(file, node)?;
        Some((*self.roles.get(&def)?, receiver))
    }

    fn method(&mut self, file: u32, node: NodeId, callee: TyId) {
        let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
            return;
        };
        if !self.roles.contains_key(&def) {
            return;
        }
        let Some((role, receiver)) = self.method_callee(file, node) else {
            return;
        };
        match role {
            Role::Drop | Role::DropInPlace | Role::Forget => {
                self.dropped(file, node, role, receiver);
            }
            Role::Cast => {
                if let (Some(source), Some(target)) = (self.ty(file, receiver), self.ty(file, node))
                {
                    self.step(file, node, source, target);
                }
            }
            _ => {}
        }
    }

    fn call(&mut self, file: u32, node: NodeId, signature: TyId) {
        let Some((role, targs, args)) = self.callee(file, node) else {
            return;
        };
        let types = &self.typed.types;
        let first = args.first().map(|&arg| NodeId::from_index(arg));
        match (role, first) {
            (Role::Drop | Role::DropInPlace | Role::Forget, Some(arg)) => {
                self.dropped(file, node, role, arg);
            }
            (Role::Discriminant | Role::VariantCount, _) => {
                let is_enum = |ty: TyId| {
                    let adts = &self.typed.adts;
                    (adts.template_of_ty(types, ty))
                        .is_some_and(|adt| adts.adts[adt as usize].is_enum)
                };
                if targs
                    .first()
                    .is_some_and(|&ty| !types.has_params(ty) && !is_enum(ty))
                {
                    let message = match role {
                        Role::Discriminant => NO_DISCRIMINANT,
                        _ => NO_VARIANTS,
                    };
                    self.report(file, node, Lint::EnumIntrinsicsNonEnums, message);
                }
            }
            (Role::Utf8 | Role::Utf8Unchecked, Some(arg)) => {
                if self.is_broken_utf8(file, arg) {
                    let (lint, message) = match role {
                        Role::Utf8 => (Lint::InvalidFromUtf8, NEVER_UTF8),
                        _ => (Lint::InvalidFromUtf8Unchecked, NO_UTF8),
                    };
                    self.report(file, node, lint, message);
                }
            }
            (Role::Null, None) => self.null_at(file, node),
            (
                Role::Access {
                    nulls,
                    empty,
                    writes,
                },
                Some(first),
            ) => {
                for &arg in args.iter().take(nulls) {
                    let arg = NodeId::from_index(arg);
                    let Some(pointee) = self.pointee(file, arg) else {
                        continue;
                    };
                    if !self.is_null(file, arg) {
                        continue;
                    }
                    if empty && self.size(pointee) == Some((0, 1)) {
                        break;
                    }
                    self.report(file, node, Lint::InvalidNullArguments, NULL_ARGUMENT);
                }
                if writes && args.len() == 2 {
                    self.casted_reference(
                        file,
                        &Site {
                            node,
                            pointer: first,
                            access: Access::Write,
                        },
                    );
                }
            }
            (Role::Cast | Role::Transmute, Some(arg)) => {
                let TyKind::Function { params, result, .. } = types.kind(signature) else {
                    return;
                };
                let Some(&source) = types.list(params).first() else {
                    return;
                };
                if role == Role::Transmute
                    && let TyKind::Reference { mutable: false, .. } = types.kind(source)
                    && let TyKind::Reference { mutable: true, .. } = types.kind(result)
                {
                    self.report(file, node, Lint::MutableTransmutes, TRANSMUTE);
                }
                let source = self.ty(file, arg).unwrap_or(source);
                self.step(file, node, source, result);
            }
            _ => {}
        }
    }

    /// `drop`, `forget` or `drop_in_place` of `arg` at call `node`.
    fn dropped(&mut self, file: u32, node: NodeId, role: Role, arg: NodeId) {
        let (types, adts) = (&self.typed.types, &self.typed.adts);
        let Some(ty) = self.ty(file, arg) else {
            return;
        };
        let value = match (role, types.kind(ty)) {
            (Role::DropInPlace, TyKind::Pointer { pointee, .. }) => pointee,
            (Role::DropInPlace, _) => return,
            _ => ty,
        };
        let kind = types.kind(value);
        let forgets = role == Role::Forget;
        let (lint, message) = if matches!(kind, TyKind::Reference { .. }) {
            match forgets {
                true => (Lint::ForgettingReferences, FORGOTTEN_REFERENCE),
                false => (Lint::DroppingReferences, DROPPED_REFERENCE),
            }
        } else if adts.is_copy(types, value) {
            match forgets {
                true => (Lint::ForgettingCopyTypes, FORGOTTEN_COPY),
                false => (Lint::DroppingCopyTypes, DROPPED_COPY),
            }
        } else if !forgets
            && adts.manually_drop != NONE
            && matches!(kind, TyKind::Adt { def, .. } if def == adts.manually_drop)
        {
            return self.report(file, node, Lint::UndroppedManuallyDrops, UNDROPPED);
        } else {
            return;
        };
        // `pattern => drop(call())` is a way to end an arm with `()`.
        if !forgets && has_effects(self.ast(file), arg) && self.is_arm(file, node) {
            return;
        }
        self.report(file, node, lint, message);
    }

    /// Whether expression `node` is the whole body of an arm.
    fn is_arm(&mut self, file: u32, node: NodeId) -> bool {
        let up = self.up(file, node);
        up.is_some_and(
            |(up, below)| matches!(self.kind(file, up), Kind::Arm { body, .. } if body == below),
        )
    }

    /// The nearest node around `node` that is no parentheses, and the node
    /// below that.
    fn up(&mut self, file: u32, node: NodeId) -> Option<(NodeId, NodeId)> {
        let ast = self.ast(file);
        let known = self.parents.entry(file).or_default();
        for whole in [false, true] {
            // (Every node of a unit is below its root.)
            if known.contains_key(&node.index()) {
                break;
            }
            let around = if whole {
                ast.root()
            } else {
                item_around(ast, node)
            };
            known.extend(parents(ast, around));
        }
        let parents = &*known;
        let mut below = node;
        loop {
            let up = NodeId::from_index(*parents.get(&below.index())?);
            match ast.node(up).kind {
                Kind::Group(_) | Kind::Attributed { .. } => below = up,
                _ => return Some((up, below)),
            }
        }
    }

    /// Whether the bytes written for `arg`, here or as a `let` or constant
    /// that it names, are no UTF-8.
    fn is_broken_utf8(&mut self, mut file: u32, arg: NodeId) -> bool {
        let mut init = self.outer_init(&mut file, arg);
        while let Kind::Unary {
            op: UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut,
            operand,
        } = self.kind(file, init)
        {
            init = self.outer_init(&mut file, operand);
        }
        let source = &self.k.files[file as usize];
        match source.ast.node(init).kind {
            Kind::Literal(id) => matches!(source.ast.literal_value(&source.text, id),
                Literal::ByteStr(bytes) if std::str::from_utf8(bytes).is_err()),
            Kind::Array(elements) => {
                let byte = |&element: &u32| {
                    let element = ungrouped(&source.ast, NodeId::from_index(element));
                    let Kind::Literal(id) = source.ast.node(element).kind else {
                        return None;
                    };
                    match *source.ast.literal(id) {
                        LitValue::Byte(byte) => Some(byte),
                        LitValue::Int(int) => Some(int.magnitude as u8),
                        _ => None,
                    }
                };
                let bytes: Option<Vec<u8>> = source.ast.list(elements).iter().map(byte).collect();
                bytes.is_some_and(|bytes| std::str::from_utf8(&bytes).is_err())
            }
            _ => false,
        }
    }

    /// [`Reader::init`], through the constants and statics of the crate too,
    /// whose file it says.
    fn outer_init(&mut self, file: &mut u32, node: NodeId) -> NodeId {
        // (Constants may name each other in a circle.)
        let mut node = self.init(*file, node);
        for _ in 0..16 {
            let Some(def) = self.named(*file, node) else {
                break;
            };
            let def = self.k.defs[def as usize];
            if !matches!(def.kind, DefKind::Const | DefKind::Static) || def.file == NONE {
                break;
            }
            let ast = self.ast(def.file);
            let Kind::Item(id) = ast.node(NodeId::from_index(def.node)).kind else {
                break;
            };
            let (ItemKind::Const { value, .. } | ItemKind::Static { value, .. }) =
                ast.item(id).kind
            else {
                break;
            };
            let Some(value) = value else {
                break;
            };
            *file = def.file;
            node = self.init(*file, value);
        }
        node
    }

    /// The definition that path `node` names.
    fn named(&self, file: u32, node: NodeId) -> Option<u32> {
        match self.kind(file, node) {
            Kind::Name | Kind::Path { .. } => self.typed.value_ref(file, node),
            _ => None,
        }
    }

    /// rustc's `expr_or_init`: expression `node` without blocks, or what the
    /// plain `let` that it names was given.
    fn init(&mut self, file: u32, node: NodeId) -> NodeId {
        let ast = self.ast(file);
        let mut node = peel_blocks(ast, node);
        while let Some(def) = self.named(file, node) {
            let def = &self.k.defs[def as usize];
            if def.kind != DefKind::Local || def.file != file {
                break;
            }
            let lets = (self.lets.entry(file)).or_insert_with(|| plain_lets(ast));
            match lets.get(&def.node) {
                Some(&init) => node = peel_blocks(ast, init),
                None => break,
            }
        }
        node
    }

    /// What a cast, or a call that casts, is given.
    fn cast_operand(&self, file: u32, node: NodeId) -> Option<NodeId> {
        match self.kind(file, node) {
            Kind::Cast { value, .. } => Some(value),
            Kind::Call { .. } => match self.callee(file, node)? {
                (Role::Cast | Role::Transmute, _, &[arg]) => Some(NodeId::from_index(arg)),
                _ => None,
            },
            _ => match self.method_callee(file, node)? {
                (Role::Cast, receiver) => Some(receiver),
                _ => None,
            },
        }
    }

    /// rustc's `peel_casts`: where the pointer `node` comes from.
    fn origin(&mut self, file: u32, mut node: NodeId) -> NodeId {
        loop {
            node = peel_blocks(self.ast(file), node);
            node = match self.cast_operand(file, node) {
                Some(operand) => operand,
                None => match self.init(file, node) {
                    init if init == node => return node,
                    init => init,
                },
            };
        }
    }

    fn is_zero(&self, file: u32, node: NodeId) -> bool {
        let ast = self.ast(file);
        matches!(ast.node(ungrouped(ast, node)).kind, Kind::Literal(id)
            if matches!(ast.literal(id), LitValue::Int(int) if int.magnitude == 0))
    }

    fn is_null_call(&self, file: u32, node: NodeId) -> bool {
        matches!(self.callee(file, node), Some((Role::Null, _, &[])))
    }

    /// Whether pointer `node` is written as a null one.
    fn is_null(&mut self, file: u32, node: NodeId) -> bool {
        let origin = self.origin(file, node);
        self.is_zero(file, origin) || self.is_null_call(file, origin)
    }

    fn pointee(&self, file: u32, node: NodeId) -> Option<TyId> {
        match self.typed.types.kind(self.ty(file, node)?) {
            TyKind::Pointer { pointee, .. } => Some(pointee),
            _ => None,
        }
    }

    /// The size and alignment of `ty`, if known and sized.
    fn size(&self, ty: TyId) -> Option<(u64, u32)> {
        if self.typed.types.has_params(ty) || !self.typed.types.is_sized(ty) {
            return None;
        }
        let layout = self.typed.layouts.layouts.get(ty as usize)?;
        Some((layout.size, layout.align))
    }

    /// Looks whether null pointer `node` is dereferenced where it is written,
    /// other than for its address.
    fn null_at(&mut self, file: u32, mut node: NodeId) {
        let ast = self.ast(file);
        let dereferenced = (self.dereferenced.entry(file)).or_insert_with(|| dereferenced(ast));
        if !dereferenced.contains_key(&uncast(ast, node).index()) {
            return;
        }
        loop {
            let pointee = self.pointee(file, node);
            if pointee.is_none_or(|t| self.size(t).is_some_and(|(size, _)| size == 0)) {
                return;
            }
            let Some((up, _)) = self.up(file, node) else {
                return;
            };
            match self.kind(file, up) {
                Kind::Cast { .. } => node = up,
                Kind::Unary {
                    op: UnOp::Deref, ..
                } => {
                    let around = self.up(file, up).map(|(around, _)| self.kind(file, around));
                    if !matches!(
                        around,
                        Some(Kind::Unary {
                            op: UnOp::RawConst | UnOp::RawMut,
                            ..
                        })
                    ) {
                        self.report(file, up, Lint::DerefNullptr, NULL_DEREF);
                    }
                    return;
                }
                _ => return,
            }
        }
    }

    /// Looks where the pointer that `node` makes from a value of type
    /// `source` goes, if it can do more than that value.
    fn step(&mut self, file: u32, node: NodeId, source: TyId, target: TyId) {
        let types = &self.typed.types;
        // (An address may be of anything.)
        let (from, weak) = match types.kind(source) {
            TyKind::Reference {
                mutable, referent, ..
            } => (Some(referent), !mutable),
            TyKind::Pointer { mutable, pointee } => (Some(pointee), !mutable),
            TyKind::Prim(_) => (None, true),
            _ => return,
        };
        let TyKind::Pointer { mutable, pointee } = types.kind(target) else {
            return;
        };
        let grows = || {
            let from = from.and_then(|from| self.size(from));
            (self.size(pointee)).is_some_and(|to| to.0 > from.map_or(0, |from| from.0))
        };
        if !(weak && mutable || grows()) {
            return;
        }
        let origin = self.origin(file, node);
        let from = self.ty(file, origin).map(|ty| self.typed.types.kind(ty));
        if !matches!(from, Some(TyKind::Reference { .. })) {
            return;
        }
        let mut sites = Vec::new();
        self.accesses(file, node, &mut sites, 0);
        for site in &sites {
            self.casted_reference(file, site);
        }
    }

    /// The accesses through pointer `node`, by another cast or through a
    /// plain `let`.
    fn accesses(&mut self, file: u32, mut node: NodeId, sites: &mut Vec<Site>, depth: u32) {
        let ast = self.ast(file);
        while let Some((up, below)) = self.up(file, node) {
            let access = match ast.node(up).kind {
                Kind::Block { tail, .. } if tail == Some(below) => {
                    node = up;
                    continue;
                }
                Kind::Label { .. } => {
                    node = up;
                    continue;
                }
                Kind::Unary {
                    op: UnOp::Deref, ..
                } => match self.up(file, up) {
                    Some((around, of)) => match ast.node(around).kind {
                        Kind::Unary {
                            op: UnOp::Borrow | UnOp::RawConst,
                            ..
                        } => Some((around, Access::Shared)),
                        Kind::Unary {
                            op: UnOp::BorrowMut | UnOp::RawMut,
                            ..
                        } => Some((around, Access::Unique)),
                        Kind::Binary { op, left, .. } if op.assigns() && left == of => {
                            Some((around, Access::Write))
                        }
                        _ => None,
                    },
                    None => None,
                },
                Kind::Let(id) if ast.let_stmt(id).init == Some(below) && depth < 8 => {
                    let pattern = ungrouped(ast, ast.let_stmt(id).pat).index();
                    let lets = (self.lets.entry(file)).or_insert_with(|| plain_lets(ast));
                    if lets.contains_key(&pattern) {
                        for used in self.uses(file, pattern) {
                            self.accesses(file, used, sites, depth + 1);
                        }
                    }
                    return;
                }
                _ if self.cast_operand(file, up) == Some(below) => {
                    node = up;
                    continue;
                }
                // (A library function that writes looks itself.)
                _ => None,
            };
            if let Some((at, access)) = access {
                sites.push(Site {
                    node: at,
                    pointer: node,
                    access,
                });
            }
            return;
        }
    }

    /// The nodes of `file` that name the local bound at `pattern`.
    fn uses(&self, file: u32, pattern: u32) -> Vec<NodeId> {
        let k = self.k;
        let bound = |def: u32| {
            let def = &k.defs[def as usize];
            def.kind == DefKind::Local && (def.file, def.node) == (file, pattern)
        };
        let nodes = (0..self.ast(file).nodes().len() as u32).map(NodeId::from_index);
        nodes
            .filter(|&node| {
                self.kind(file, node) == Kind::Name || {
                    matches!(self.kind(file, node), Kind::Path { .. })
                }
            })
            .filter(|&node| self.typed.value_ref(file, node).is_some_and(bound))
            .collect()
    }

    /// Checks one access through a pointer that may come from a reference:
    /// rustc's `InvalidReferenceCasting`.
    fn casted_reference(&mut self, file: u32, site: &Site) {
        let init = self.init(file, site.pointer);
        let types = &self.typed.types;
        let end = self.ty(file, init).map(|ty| types.kind(ty));
        let Some(TyKind::Pointer { mutable, pointee }) = end else {
            return;
        };
        let origin = self.origin(file, init);
        let start = self.ty(file, origin).map(|ty| types.kind(ty));
        let Some(TyKind::Reference {
            mutable: unique,
            referent,
            ..
        }) = start
        else {
            return;
        };
        let writes = site.access != Access::Shared && mutable && !unique;
        if writes && !self.is_celled(referent, None, 0) {
            let message = match site.access {
                Access::Write => WRITE_THROUGH,
                _ => UNIQUE_THROUGH,
            };
            return self.report(file, site.node, Lint::InvalidReferenceCasting, message);
        }
        // What the reference is of: a part of something larger is no limit.
        let mut whole = self.init(file, origin);
        if let Kind::Unary {
            op: UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut,
            operand,
        } = self.kind(file, whole)
        {
            whole = ungrouped(self.ast(file), operand);
        }
        if matches!(
            self.kind(file, whole),
            Kind::Index { .. }
                | Kind::Field { .. }
                | Kind::Unary {
                    op: UnOp::Deref,
                    ..
                }
        ) {
            return;
        }
        let Some(ty) = self.ty(file, whole) else {
            return;
        };
        if matches!(
            types.kind(ty),
            TyKind::Reference { .. } | TyKind::Pointer { .. } | TyKind::Function { .. }
        ) {
            return;
        }
        if let (Some(from), Some(whole), Some(to)) =
            (self.size(referent), self.size(ty), self.size(pointee))
            && to.0 > from.0.max(whole.0)
        {
            self.report(file, site.node, Lint::InvalidReferenceCasting, BIGGER);
        }
    }

    /// Whether every part of `ty` that has a size is in an `UnsafeCell`.
    /// The parameters of a declaration's field stand for `args`.
    fn is_celled(&self, ty: TyId, args: Option<&[TyId]>, depth: u32) -> bool {
        let (types, adts) = (&self.typed.types, &self.typed.adts);
        if depth > 32 {
            return false;
        }
        if self.size(ty).is_some_and(|(size, _)| size == 0) {
            return true;
        }
        match types.kind(ty) {
            TyKind::Adt { def, targs, .. } => {
                if def == adts.unsafe_cell || def == adts.phantom_data {
                    return true;
                }
                // (Of a generic type there is only the declaration. What its
                // own fields give their parameters is taken for celled.)
                let (at, args) = match (adts.inst_of.get(&ty), args) {
                    (Some(&at), _) => (at, None),
                    (None, Some(_)) if targs != List::EMPTY => return true,
                    (None, _) => match adts.of_def.get(&def) {
                        Some(&at) => (at, Some(types.list(targs))),
                        None => return true,
                    },
                };
                let adt = &adts.adts[at as usize];
                !adt.is_enum
                    && (adts.variant_fields(adt.first).iter())
                        .all(|field| self.is_celled(field.ty, args, depth + 1))
            }
            TyKind::Tuple(items) => {
                (types.list(items).iter()).all(|&item| self.is_celled(item, args, depth + 1))
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                self.is_celled(elem, args, depth + 1)
            }
            TyKind::Param { index, .. } => {
                let arg = args.and_then(|args| args.get(index as usize));
                arg.is_some_and(|&arg| self.is_celled(arg, None, depth + 1))
            }
            _ => false,
        }
    }
}

/// Whether evaluating `node` may do more than give a value: rustc's
/// `can_have_side_effects`.
fn has_effects(ast: &Ast, node: NodeId) -> bool {
    let any =
        |list| (ast.list(list).iter()).any(|&item| has_effects(ast, NodeId::from_index(item)));
    match ast.node(node).kind {
        Kind::Name
        | Kind::Path { .. }
        | Kind::Qualified { .. }
        | Kind::Literal(_)
        | Kind::DeferredLiteral(_)
        | Kind::OffsetOf { .. } => false,
        Kind::Group(inner) => has_effects(ast, inner),
        Kind::Unary {
            op: UnOp::Try | UnOp::Await,
            ..
        } => true,
        Kind::Unary { operand, .. } => has_effects(ast, operand),
        Kind::Field { value, .. } | Kind::Index { value, .. } | Kind::Cast { value, .. } => {
            has_effects(ast, value)
        }
        Kind::Binary { op, left, right } => {
            op.assigns() || op == BinOp::Assign || has_effects(ast, left) || has_effects(ast, right)
        }
        Kind::Array(items) | Kind::Tuple(items) => any(items),
        Kind::Repeat { value, .. } => has_effects(ast, value),
        Kind::FieldInit { value, .. } => has_effects(ast, value),
        Kind::Struct { fields, base, .. } => {
            any(fields) || base.is_some_and(|base| has_effects(ast, base))
        }
        _ => true,
    }
}

/// The item whose nodes `node` is among, or the root: the storage has an item
/// after what is in it.
fn item_around(ast: &Ast, node: NodeId) -> NodeId {
    let span = ast.node(node).span;
    let after = (node.index()..).zip(&ast.nodes()[node.index() as usize..]);
    let mut items = after.filter(|(_, around)| {
        matches!(around.kind, Kind::Item(_))
            && around.span.lo <= span.lo
            && span.hi <= around.span.hi
    });
    items
        .next()
        .map_or(ast.root(), |(at, _)| NodeId::from_index(at))
}

/// `node` without the casts and parentheses around it.
fn uncast(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Group(inner)
    | Kind::Attributed { owned: inner, .. }
    | Kind::Cast { value: inner, .. } = ast.node(node).kind
    {
        node = inner;
    }
    node
}

/// The expressions that a `*` stands before, each [`uncast`].
fn dereferenced(ast: &Ast) -> FxMap<u32, ()> {
    let operand = |node: &Node| match node.kind {
        Kind::Unary {
            op: UnOp::Deref,
            operand,
        } => Some((uncast(ast, operand).index(), ())),
        _ => None,
    };
    ast.nodes().iter().filter_map(operand).collect()
}
