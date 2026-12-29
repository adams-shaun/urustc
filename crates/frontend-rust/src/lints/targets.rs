//! What each builtin attribute applies to: the kinds of node that rustc's
//! attribute parsers allow (`rustc_attr_parsing`, `AllowedTargets`), for a
//! crate that a rustc command line compiles.
//!
//! An attribute on another node is an error or a lint, by a table. The
//! lint is `unused_attributes`, or `useless_deprecated` for `deprecated`,
//! `misplaced_diagnostic_attributes` for `diagnostic::` ones and
//! `invalid_doc_attributes` for the options of `doc`. An attribute of the
//! whole crate says instead where it belongs. `inline`, `repr` and `doc`
//! decide by their arguments.
//!
//! Reading an attribute costs a configuration of its owner. The attribute
//! index therefore lists only the owners with a word that some possible
//! kind of theirs does not allow ([`suspect`]); the check itself then reads
//! the attribute and settles the kind, for which members need their block.

use std::borrow::Cow;

use super::attrs::{abi_name, string_value, unknown_diagnostic};
use super::docattrs::{LayerKind, for_indexed_layers};
use super::{LResult, Levels, Lint, LintError, Linter};
use crate::attr::{AttrInput, AttrItem, AttrKind};
use crate::configuration::AttrEffect;
use crate::expand::attrs::{is_builtin_attr, mentions, peek_path};
use crate::lexer::{Punct, TokenKind};
use crate::names::{FxMap, NONE, node_key};
use crate::short::Short;
use crate::syntax::{Ast, GenericKind, ItemKind, Kind, ListId, NodeId};
use crate::tree::{Delim, Forest, NodeKind, Style};
use crate::types::foreign::is_variadic_param;

const INNER: &str = "custom inner attributes are unstable";
const ON_EXPRESSION: &str = "attributes on expressions are experimental";
const ON_PARAMETER: &str = "documentation comments cannot be applied to function parameters";
const INSTRUCTION_SET: &str = "the target does not support `#[instruction_set]`";

/// Declares the kinds of node, each with what a message calls its nodes.
macro_rules! kinds {
    ($($(#[$doc:meta])* $kind:ident = $plural:literal,)*) => {
        /// The kinds of node, as rustc's `Target` tells them apart.
        #[derive(Clone, Copy)]
        pub(super) enum On {
            $($(#[$doc])* $kind,)*
        }

        /// What a message calls the nodes of each kind.
        const PLURALS: &[&str] = &[$($plural,)*];
    };
}

kinds! {
    ExternCrate = "extern crates",
    Use = "use statements",
    Static = "statics",
    Const = "constants",
    Fn = "functions",
    Closure = "closures",
    Mod = "modules",
    ForeignMod = "foreign modules",
    TyAlias = "type aliases",
    Enum = "enums",
    Variant = "enum variants",
    Struct = "structs",
    Field = "struct fields",
    Union = "unions",
    Trait = "traits",
    TraitAlias = "trait aliases",
    Impl = "inherent impl blocks",
    TraitImpl = "trait impl blocks",
    Expression = "expressions",
    Statement = "statements",
    Arm = "match arms",
    InherentConst = "associated consts",
    TraitConst = "associated consts",
    ImplConst = "associated consts",
    InherentFn = "inherent methods",
    /// A trait's function without a body, and with one.
    RequiredFn = "required trait methods",
    ProvidedFn = "provided trait methods",
    ImplFn = "trait methods in impl blocks",
    InherentTy = "associated types",
    TraitTy = "associated types",
    ImplTy = "associated types",
    ForeignFn = "foreign functions",
    ForeignStatic = "foreign statics",
    ForeignTy = "foreign types",
    LifetimeParam = "lifetime parameters",
    TypeParam = "type parameters",
    ConstParam = "const parameters",
    MacroDef = "macro defs",
    Param = "function params",
    PatField = "pattern fields",
    ExprField = "struct fields",
    WherePredicate = "where predicates",
    MacroCall = "macro calls",
    Crate = "crates",
    ForLoop = "for loops",
    While = "while loops",
    Loop = "loops",
    Break = "break expressions",
}

/// A set of kinds, one bit each.
pub(super) type Kinds = u64;

pub(super) const fn of(kinds: &[On]) -> Kinds {
    let mut set = 0;
    let mut at = 0;
    while at < kinds.len() {
        set |= 1 << kinds[at] as u32;
        at += 1;
    }
    set
}

pub(super) const CRATE: Kinds = of(&[On::Crate]);
pub(super) const PARAM: Kinds = of(&[On::Param]);
/// What has attributes that rustc drops with it.
const UNREAD: Kinds = 0;
const CALL: Kinds = of(&[On::MacroCall]);
const WHERE: Kinds = of(&[On::WherePredicate]);
const CLOSURE: Kinds = of(&[On::Closure]);
const MACRO: Kinds = of(&[On::MacroDef]);
const STATIC: Kinds = of(&[On::Static]);
pub(super) const CONST: Kinds = of(&[On::Const]);
const FOREIGN_FN: Kinds = of(&[On::ForeignFn]);
const FOREIGN_VALUES: Kinds = of(&[On::ForeignFn, On::ForeignStatic]);
const TYPES: Kinds = of(&[On::Struct, On::Enum, On::Union]);
/// The functions with a body, and the methods.
const DEFINED: Kinds = of(&[On::Fn, On::InherentFn, On::ProvidedFn, On::ImplFn]);
const REQUIRED: Kinds = of(&[On::RequiredFn]);
const CONSTS: Kinds = of(&[On::InherentConst, On::TraitConst, On::ImplConst]);
const TYPE_MEMBERS: Kinds = of(&[On::InherentTy, On::TraitTy, On::ImplTy]);
const IMPLS: Kinds = of(&[On::Impl, On::TraitImpl]);
/// What several attributes were once accepted on.
const LEGACY: Kinds = of(&[On::Field, On::Arm, On::MacroDef]);

/// Where an attribute may be: on the kinds of `allowed`; the others are an
/// error or a lint, and those of `except` the other of the two.
#[derive(Clone, Copy)]
pub(super) struct Rule {
    pub(super) allowed: Kinds,
    warns: bool,
    except: Kinds,
}

/// An attribute that is an error on all but `allowed` and, a lint, `warned`.
const fn only(allowed: Kinds, warned: Kinds) -> Option<Rule> {
    Some(Rule {
        allowed,
        warns: false,
        except: warned,
    })
}

/// An attribute that is a lint on all but `allowed` and, an error, `refused`.
const fn mostly(allowed: Kinds, refused: Kinds) -> Option<Rule> {
    Some(Rule {
        allowed,
        warns: true,
        except: refused,
    })
}

/// The expressions, by the kinds that some attributes tell apart.
const EXPRESSIONS: Kinds =
    CLOSURE | of(&[On::Expression, On::ForLoop, On::While, On::Loop, On::Break]);
/// Where documentation is lost.
const UNDOCUMENTED: Kinds = EXPRESSIONS
    | CALL
    | of(&[
        On::ForeignMod,
        On::Statement,
        On::Arm,
        On::PatField,
        On::ExprField,
        On::LifetimeParam,
        On::TypeParam,
        On::ConstParam,
    ]);
/// Where `doc(alias = ..)` names nothing to find.
pub(super) const NO_ALIAS: Kinds = IMPLS
    | CRATE
    | EXPRESSIONS
    | of(&[
        On::Statement,
        On::Arm,
        On::ForeignMod,
        On::InherentTy,
        On::ImplTy,
        On::ImplConst,
    ]);
/// Where an idle `deprecated` is only an unused attribute.
const USED_ELSEWHERE: Kinds = CLOSURE | CALL | of(&[On::Expression, On::Statement, On::Arm]);

const INLINE: Option<Rule> = only(
    DEFINED | CLOSURE,
    REQUIRED | FOREIGN_FN | LEGACY | CONSTS | CALL,
);

/// The rule of builtin attribute `name`, but for those that expand, take
/// any node or are the library's own.
fn rule(name: &str) -> Option<Rule> {
    match name {
        "cold" => mostly(DEFINED | FOREIGN_FN | CLOSURE, PARAM),
        "export_name" => only(STATIC | DEFINED, LEGACY | CALL),
        "naked" => only(DEFINED, CALL),
        "track_caller" => only(DEFINED | REQUIRED | FOREIGN_FN | CLOSURE, LEGACY | CALL),
        // `lints::linkage` reports a constant.
        "no_mangle" => mostly(
            STATIC | of(&[On::Fn, On::InherentFn, On::ImplFn, On::Const]),
            CLOSURE | PARAM,
        ),
        "used" => only(STATIC, CALL),
        "target_feature" => only(DEFINED, of(&[On::Statement]) | LEGACY | CALL),
        "instruction_set" => mostly(DEFINED | CLOSURE, PARAM),
        "link_name" => mostly(FOREIGN_VALUES, PARAM),
        "link" => mostly(of(&[On::ForeignMod]), PARAM),
        "link_section" => mostly(STATIC | DEFINED, PARAM),
        "link_ordinal" => only(FOREIGN_VALUES, CALL),
        "crate_name" | "crate_type" | "recursion_limit" | "type_length_limit" | "no_std"
        | "no_main" | "windows_subsystem" | "no_builtins" | "feature" => mostly(CRATE, PARAM),
        "move_size_limit"
        | "pattern_complexity_limit"
        | "no_core"
        | "panic_runtime"
        | "needs_panic_runtime"
        | "profiler_runtime"
        | "default_lib_allocator"
        | "register_tool"
        | "needs_allocator"
        | "compiler_builtins"
        | "reexport_test_harness_main"
        | "test_runner" => only(CRATE, 0),
        "debugger_visualizer" => only(CRATE | of(&[On::Mod]), 0),
        "deprecated" => mostly(
            TYPES
                | REQUIRED
                | FOREIGN_VALUES
                | STATIC
                | MACRO
                | CRATE
                | of(&[
                    On::Fn,
                    On::InherentFn,
                    On::ProvidedFn,
                    On::InherentConst,
                    On::TraitConst,
                    On::InherentTy,
                    On::TraitTy,
                    On::ImplConst,
                    On::ImplTy,
                    On::Mod,
                    On::Const,
                    On::TyAlias,
                    On::Use,
                    On::ForeignTy,
                    On::Field,
                    On::Trait,
                    On::Variant,
                    On::Impl,
                ]),
            WHERE | PARAM,
        ),
        "inline" => INLINE,
        "allow" | "warn" | "deny" | "forbid" | "expect" => only(!(WHERE | CALL), CALL),
        "automatically_derived" => mostly(of(&[On::TraitImpl]), CRATE | WHERE | PARAM),
        "macro_use" | "macro_escape" => mostly(of(&[On::Mod, On::ExternCrate]), WHERE | PARAM),
        "macro_export" => mostly(MACRO, CRATE | WHERE | PARAM),
        "must_use" => mostly(
            TYPES
                | REQUIRED
                | FOREIGN_FN
                | of(&[On::Fn, On::ProvidedFn, On::InherentFn, On::Trait]),
            WHERE | PARAM,
        ),
        "no_implicit_prelude" => mostly(CRATE | of(&[On::Mod]), PARAM),
        "no_link" => only(of(&[On::ExternCrate]), LEGACY),
        "non_exhaustive" => only(of(&[On::Enum, On::Struct, On::Variant]), LEGACY | CALL),
        "path" => mostly(of(&[On::Mod]), CRATE | PARAM),
        "proc_macro" | "proc_macro_attribute" | "proc_macro_derive" => {
            only(of(&[On::Fn]), CRATE | CALL)
        }
        "panic_handler" => only(of(&[On::Fn]), 0),
        "ignore" | "should_panic" => mostly(of(&[On::Fn]), WHERE | PARAM),
        "coroutine" => only(CLOSURE, 0),
        "optimize" => only(DEFINED | CLOSURE, 0),
        "coverage" => only(DEFINED | CLOSURE | IMPLS | CRATE | of(&[On::Mod]), 0),
        "sanitize" => only(
            DEFINED | CLOSURE | IMPLS | CRATE | STATIC | of(&[On::Mod]),
            0,
        ),
        "thread_local" => only(STATIC | of(&[On::ForeignStatic]), 0),
        "linkage" => only(DEFINED | STATIC | FOREIGN_VALUES, 0),
        "ffi_const" | "ffi_pure" => only(FOREIGN_FN, 0),
        "may_dangle" => only(of(&[On::TypeParam, On::LifetimeParam]), 0),
        "marker" => only(of(&[On::Trait]), 0),
        "fundamental" => only(of(&[On::Struct, On::Trait]), 0),
        "must_not_suspend" => only(TYPES | of(&[On::Trait]), 0),
        "pin_v2" => only(TYPES, 0),
        "collapse_debuginfo" => only(MACRO, 0),
        "allow_internal_unstable" | "allow_internal_unsafe" => only(MACRO | of(&[On::Fn]), 0),
        _ => None,
    }
}

/// The rule of a hint of `repr`, or of an empty list.
fn repr_rule(hint: &str) -> Option<Rule> {
    match hint {
        "" | "align" | "C" | "Rust" | "transparent" => only(TYPES, CALL),
        "packed" => only(of(&[On::Struct, On::Union]), CALL),
        "simd" => only(of(&[On::Struct]), 0),
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64" | "i128"
        | "isize" => only(of(&[On::Enum]), CALL),
        _ => None,
    }
}

/// The rule of an option of `doc` that is the crate's.
pub(super) fn doc_rule(option: &str) -> Option<Rule> {
    match option {
        "html_favicon_url"
        | "html_logo_url"
        | "html_playground_url"
        | "issue_tracker_base_url"
        | "html_root_url"
        | "html_no_source"
        | "no_crate_inject"
        | "rust_logo" => mostly(CRATE, 0),
        "inline" | "no_inline" => mostly(of(&[On::Use, On::ExternCrate]), 0),
        _ => None,
    }
}

/// The rule of `diagnostic::name`.
fn diagnostic_rule(name: &str) -> Option<Rule> {
    match name {
        "on_unimplemented" => mostly(of(&[On::Trait]), 0),
        "do_not_recommend" | "on_const" => mostly(of(&[On::TraitImpl]), 0),
        "on_move" | "on_type_error" => mostly(TYPES, 0),
        "on_unmatched_args" | "opaque" => mostly(MACRO, 0),
        "on_unknown" => mostly(CRATE | of(&[On::Use, On::Mod]), 0),
        _ => None,
    }
}

/// The innermost node that attributed node `node` owns.
pub(super) fn owned(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Attributed { owned, .. } = ast.node(node).kind {
        node = owned;
    }
    node
}

/// The kinds that attributed node `owner` of unit `file` may be of, without
/// a look at what holds it: more than one for a member. An expanded macro
/// call has its output here.
fn kinds(ast: &Ast, file: u32, owner: NodeId) -> Kinds {
    let node = owned(ast, owner);
    if node == ast.root() || matches!(ast.node(node).kind, Kind::Crate(_)) {
        return if file == 0 { CRATE } else { of(&[On::Mod]) };
    }
    let kind = match ast.node(node).kind {
        Kind::Item(id) => return item_kinds(&ast.item(id).kind),
        Kind::FieldDef(_) => return of(&[On::Field, On::Param]),
        Kind::Variant(_) => On::Variant,
        Kind::Generic(id) => match ast.generic(id).kind {
            GenericKind::Lifetime => On::LifetimeParam,
            GenericKind::Type => On::TypeParam,
            GenericKind::Const => On::ConstParam,
        },
        Kind::Parameter { .. } | Kind::Receiver { .. } | Kind::Variadic => On::Param,
        Kind::PatternField { .. } => On::PatField,
        Kind::FieldInit { .. } => On::ExprField,
        Kind::Arm { .. } => On::Arm,
        Kind::Where { .. } => On::WherePredicate,
        Kind::Let(_) => On::Statement,
        Kind::Macro { .. } | Kind::Expansion { .. } => On::MacroCall,
        // The attributes in a function's body are the function's.
        Kind::Block { .. } => return DEFINED | expression_kinds(ast, node) | CALL,
        _ => return expression_kinds(ast, node) | CALL,
    };
    of(&[kind])
}

fn item_kinds(item: &ItemKind) -> Kinds {
    match item {
        ItemKind::Function(sig) if sig.body.is_some() => DEFINED,
        ItemKind::Function(_) => REQUIRED | FOREIGN_FN,
        ItemKind::Struct { .. } => of(&[On::Struct]),
        ItemKind::Enum { .. } => of(&[On::Enum]),
        ItemKind::Union { .. } => of(&[On::Union]),
        ItemKind::Trait { is_alias: true, .. } => of(&[On::TraitAlias]),
        ItemKind::Trait { .. } => of(&[On::Trait]),
        ItemKind::Impl {
            trait_path: Some(_),
            ..
        } => of(&[On::TraitImpl]),
        ItemKind::Impl { .. } => of(&[On::Impl]),
        ItemKind::Const { .. } => CONSTS | of(&[On::Const]),
        ItemKind::Static { .. } => STATIC | of(&[On::ForeignStatic]),
        ItemKind::TypeAlias { .. } => TYPE_MEMBERS | of(&[On::TyAlias, On::ForeignTy]),
        ItemKind::Module { .. } => of(&[On::Mod]),
        ItemKind::Use(_) => of(&[On::Use]),
        ItemKind::ExternCrate { .. } => of(&[On::ExternCrate]),
        ItemKind::ExternBlock { .. } => of(&[On::ForeignMod]),
        ItemKind::MacroRules(_) | ItemKind::MacroDef { .. } => MACRO,
        ItemKind::MacroInvocation(_) => CALL,
        ItemKind::ForeignType { .. } => of(&[On::ForeignTy]),
    }
}

/// The kind of expression or expression statement `node`.
fn expression_kinds(ast: &Ast, node: NodeId) -> Kinds {
    let mut node = node;
    let kind = loop {
        node = owned(ast, node);
        break match ast.node(node).kind {
            Kind::Statement { expr, .. } | Kind::Group(expr) => {
                node = expr;
                continue;
            }
            Kind::Closure { .. } | Kind::ConstClosure(_) => On::Closure,
            Kind::Block { flavor, .. } if flavor.is_coroutine() => On::Closure,
            Kind::Loop(_) => On::Loop,
            Kind::While { .. } => On::While,
            Kind::For { .. } => On::ForLoop,
            Kind::Break { .. } => On::Break,
            _ => On::Expression,
        };
    };
    of(&[kind])
}

/// Whether an attribute of attributed node `owner` of unit `file` may be one
/// that it does not take, by a look at the attributes' names.
pub(super) fn suspects((ast, src): (&Ast, &str), file: u32, owner: NodeId) -> bool {
    let Kind::Attributed { first, end, .. } = ast.node(owner).kind else {
        return false;
    };
    let forest = ast.attr_forest();
    let kinds = kinds(ast, file, owner);
    let refused = |rule: Option<Rule>| rule.is_some_and(|rule| kinds & !rule.allowed != 0);
    let word_at = |at: u32| &src[forest.node(at).span.range()];
    // An attribute named at token node `at` of a capture that ends at
    // `after`.
    let suspect = |at: u32, after: u32| {
        let word = word_at(at);
        let (list, path) = match at + 1 < after {
            true => {
                let next = forest.node(at + 1);
                (next.group(), next.is_punct(Punct::PathSep))
            }
            false => (None, false),
        };
        if path {
            return word == "diagnostic" || kinds & EXPRESSIONS != 0;
        }
        if list.is_some_and(|delim| delim != Delim::Paren) {
            return true;
        }
        match word {
            "repr" => kinds & !of(&[On::Struct]) != 0,
            "instruction_set" | "no_link" => true,
            "track_caller" if kinds & CLOSURE != 0 || is_async_body(ast, owner) => true,
            "doc" if kinds & (UNDOCUMENTED | PARAM) != 0 => true,
            // Its options are read unless it is a comment. (A value that expands
            // has to become a string.)
            "doc" if at + 3 < after => list.is_some(),
            "doc" => list.is_some() || string_value(forest, src, at + 2, after).is_none(),
            "deprecated" if kinds & of(&[On::ImplConst, On::ImplTy]) != 0 => true,
            "link" if is_rust_block(ast, src, owner) => true,
            "macro_export" if kinds & MACRO != 0 => {
                is_macro_item(ast, owner) || super::forms::suspects(forest, word, at, after)
            }
            _ if kinds == CRATE && !is_builtin_attr(word) => true,
            _ => refused(rule(word)) || super::forms::suspects(forest, word, at, after),
        }
    };
    // The names of the attributes that a rule may be about.
    let mut names: Short<u32, 8> = Short::new(0);
    for capture in &ast.attr_captures()[first as usize..end as usize] {
        let after = capture.after;
        let Some((at, tool)) = peek_path(forest, src, capture.first, after) else {
            // A comment.
            if kinds & (UNDOCUMENTED | PARAM) != 0 {
                return true;
            }
            continue;
        };
        let word = word_at(at);
        let listed = at + 1 < after && forest.node(at + 1).group() == Some(Delim::Paren);
        if listed && kinds != CRATE && is_of_library(word) {
            continue;
        }
        names.push(at);
        let found = match word {
            // Its predicate's words are no names of attributes, most of
            // them.
            "cfg_attr" => (at + 1..after)
                .filter(|&at| forest.node(at).kind == NodeKind::Token(TokenKind::Ident))
                .any(|at| suspect(at, after)),
            _ => tool && forest.node(capture.first + 1).is_punct(Punct::Not) || suspect(at, after),
        };
        if found {
            return true;
        }
    }
    let repeats = |at: usize| {
        let others = names[at + 1..].iter().map(|&at| word_at(at));
        super::forms::repeats(word_at(names[at]), others)
    };
    (0..names.len().saturating_sub(1)).any(repeats)
}

/// Whether `word` names an attribute that says how stable an item of the
/// library is. Most of its items have one, and no rule here is about them.
fn is_of_library(word: &str) -> bool {
    matches!(
        word,
        "stable" | "unstable" | "rustc_const_stable" | "rustc_const_unstable"
    )
}

/// Whether attributed node `owner` is an `async` function with a body.
fn is_async_body(ast: &Ast, owner: NodeId) -> bool {
    match ast.node(owned(ast, owner)).kind {
        Kind::Item(id) => matches!(ast.item(id).kind,
            ItemKind::Function(sig) if sig.is_async && sig.body.is_some()),
        _ => false,
    }
}

/// Whether attributed node `owner` is an `extern "Rust"` block.
fn is_rust_block(ast: &Ast, src: &str, owner: NodeId) -> bool {
    match ast.node(owned(ast, owner)).kind {
        Kind::Item(id) => match ast.item(id).kind {
            ItemKind::ExternBlock { abi, .. } => abi_name(ast, src, abi) == "Rust",
            _ => false,
        },
        _ => false,
    }
}

/// Whether attributed node `owner` is a `macro` item, not a `macro_rules!`.
fn is_macro_item(ast: &Ast, owner: NodeId) -> bool {
    matches!(ast.node(owned(ast, owner)).kind,
        Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::MacroDef { .. }))
}

/// What settles the kind of an owner.
struct Settled {
    /// The attributed members of the blocks and function-pointer types of
    /// each unit read, by node.
    members: FxMap<u64, Member>,
    /// The attributed bodies of functions, with their attributes in them.
    bodies: FxMap<u64, ()>,
    read: Vec<u32>,
    /// The expanded macro calls whose output replaced them, by node.
    slots: Vec<u64>,
}

/// What a member is one of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    Impl,
    TraitImpl,
    Trait,
    Foreign,
    /// A parameter of a function pointer's type, or the `...` of a function
    /// with a body.
    Parameter,
}

impl Settled {
    fn new(linter: &Linter<'_>) -> Settled {
        let invocations = &linter.expanded.state.invocations;
        let mut slots: Vec<u64> = (invocations.iter())
            .map(|call| node_key(call.file, call.slot))
            .collect();
        slots.sort_unstable();
        Settled {
            members: FxMap::default(),
            bodies: FxMap::default(),
            read: Vec::new(),
            slots,
        }
    }

    /// The kind of attributed node `owner` of unit `file`: [`UNREAD`] for
    /// the `...` of a declaration or of a function pointer.
    fn kind(&mut self, ast: &Ast, file: u32, owner: NodeId) -> Kinds {
        let node = owned(ast, owner);
        let found = kinds(ast, file, owner);
        if !matches!(ast.node(node).kind, Kind::Item(_)) {
            let call = node_key(file, node.index());
            if self.slots.binary_search(&call).is_ok() {
                return CALL;
            }
        }
        let variadic = is_variadic_param(ast, node);
        if found.count_ones() == 1 && !variadic {
            return found;
        }
        if !self.read.contains(&file) {
            self.read.push(file);
            self.read(ast, file);
        }
        let key = node_key(file, owner.index());
        if variadic && !self.members.contains_key(&key) {
            return UNREAD;
        }
        let found = match found & (EXPRESSIONS | CALL) {
            0 => found,
            _ if self.bodies.contains_key(&key) => DEFINED,
            expression => expression & EXPRESSIONS,
        };
        found
            & match self.members.get(&key) {
                Some(Member::Impl) => of(&[On::InherentFn, On::InherentConst, On::InherentTy]),
                Some(Member::TraitImpl) => of(&[On::ImplFn, On::ImplConst, On::ImplTy]),
                Some(Member::Trait) => {
                    of(&[On::RequiredFn, On::ProvidedFn, On::TraitConst, On::TraitTy])
                }
                Some(Member::Foreign) => FOREIGN_VALUES | of(&[On::ForeignTy]),
                Some(Member::Parameter) => PARAM,
                None => STATIC | EXPRESSIONS | of(&[On::Fn, On::Const, On::TyAlias, On::Field]),
            }
    }

    /// Lists the attributed members of unit `file`.
    fn read(&mut self, ast: &Ast, file: u32) {
        for item in ast.items() {
            let (items, member) = match item.kind {
                ItemKind::Function(sig) => {
                    let Some(body) = sig.body else {
                        continue;
                    };
                    if let Kind::Attributed { .. } = ast.node(body).kind {
                        self.bodies.insert(node_key(file, body.index()), ());
                    }
                    let last = ast.list(sig.params).last();
                    let last = last.map(|&raw| NodeId::from_index(raw));
                    if let Some(tail) = last.filter(|&at| is_variadic_param(ast, at))
                        && let Some(around) = ast.settled_wrapper(tail)
                    {
                        let key = node_key(file, around.index());
                        self.members.insert(key, Member::Parameter);
                    }
                    continue;
                }
                ItemKind::Trait { items, .. } => (items, Member::Trait),
                ItemKind::Impl {
                    trait_path: Some(_),
                    items,
                    ..
                } => (items, Member::TraitImpl),
                ItemKind::Impl { items, .. } => (items, Member::Impl),
                ItemKind::ExternBlock { items, .. } => (items, Member::Foreign),
                _ => continue,
            };
            self.list(ast, file, items, member);
        }
        for pointer in ast.fn_types() {
            self.list(ast, file, pointer.params, Member::Parameter);
        }
    }

    fn list(&mut self, ast: &Ast, file: u32, items: ListId, member: Member) {
        for &raw in ast.list(items) {
            let mut node = NodeId::from_index(raw);
            if is_variadic_param(ast, node) {
                continue;
            }
            if let Some(around) = ast.settled_wrapper(node) {
                (self.members).insert(node_key(file, around.index()), member);
            }
            while let Kind::Attributed { owned, .. } = ast.node(node).kind {
                self.members.insert(node_key(file, node.index()), member);
                node = owned;
            }
            match ast.node(node).kind {
                Kind::Expansion { items, .. } => self.list(ast, file, items, member),
                Kind::Item(id) => match ast.item(id).kind {
                    ItemKind::Function(sig) => {
                        if let Some(body) = sig.body {
                            self.members.insert(node_key(file, body.index()), member);
                        }
                    }
                    ItemKind::MacroInvocation(call) => {
                        if let Kind::Expansion { items, .. } = ast.node(call).kind {
                            self.list(ast, file, items, member);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
}

/// The first word of each element of `group`, and of those of `test(..)` in
/// it: the options of a `doc` or the hints of a `repr`.
fn heads<'s>(forest: &Forest, src: &'s str, group: u32) -> Vec<&'s str> {
    let mut words = Vec::new();
    for element in super::elements(forest, group) {
        let word = &src[forest.node(element.start).span.range()];
        let list = element.start + 1;
        if word == "test" && list < element.end && forest.node(list).group().is_some() {
            words.extend(heads(forest, src, list));
        } else {
            words.push(word);
        }
    }
    words
}

/// Reports the attributes on nodes that do not take them.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    let state = &linter.expanded.state;
    if state.config.session.is_none() {
        return Ok(());
    }
    let mut found = Vec::new();
    let mut settled = Settled::new(linter);
    let k = linter.k;
    for_indexed_layers(linter, LayerKind::Targets, |file, owner, attrs| {
        let source = &k.files[file as usize];
        let kind = settled.kind(&source.ast, file, owner);
        let mut reader = Reader {
            linter,
            ast: &source.ast,
            src: &source.text,
            file,
            owner,
            kind: if kind == UNREAD { PARAM } else { kind },
            attribute_at: 0,
            said: Default::default(),
            seen: Vec::new(),
            features: Vec::new(),
            tools: Vec::new(),
            lists: Vec::new(),
            found: Vec::new(),
        };
        for effect in attrs {
            if let AttrKind::Normal(item) = effect.attr.kind
                && kind != UNREAD
            {
                reader.attribute(effect, &item)?;
            }
        }
        reader.documentation(attrs)?;
        reader.exported(attrs)?;
        reader.linked(attrs);
        if !reader.found.is_empty() {
            found.push((file, owner, reader.kind, reader.found));
        }
        Ok(())
    })?;
    for (file, owner, kind, lints) in found {
        let levels = levels_of(linter, file, owner, kind);
        for (lint, error, misplaced) in lints {
            if misplaced {
                linter.misplaced.insert((error.file, error.offset), ());
            }
            linter.report(&levels, lint, error)?;
        }
    }
    Ok(())
}

/// The lint levels at attributed node `owner` of unit `file`: rustc takes
/// those around a macro call, whose own attributes say nothing.
fn levels_of(linter: &mut Linter<'_>, file: u32, owner: NodeId, kind: Kinds) -> Levels {
    let state = &linter.expanded.state;
    let link = match state.link_of(file, owner) {
        NONE => {
            let lo = linter.k.files[file as usize].ast.node(owner).span.lo;
            state.link_around(linter.k, file, lo)
        }
        link if kind == CALL => state.lint_chain[link as usize].parent,
        link => link,
    };
    linter.chain_levels(link)
}

/// Reads the attributes of one owner.
pub(super) struct Reader<'l, 'a> {
    pub(super) linter: &'l Linter<'a>,
    pub(super) ast: &'a Ast,
    pub(super) src: &'a str,
    pub(super) file: u32,
    pub(super) owner: NodeId,
    kind: Kinds,
    /// The attribute being read.
    pub(super) attribute_at: u32,
    /// What its `doc` attributes said.
    pub(super) said: super::docoptions::Said,
    /// The names of the attributes read that may stand once, and the
    /// features they ask for.
    pub(super) seen: Vec<&'a str>,
    pub(super) features: Vec<&'a str>,
    /// The tools registered so far, for lints or else for attributes.
    pub(super) tools: Vec<(bool, &'a str)>,
    /// The `macro_use` attributes that name macros.
    pub(super) lists: Vec<u32>,
    /// The lints, and whether each says that the attribute has no effect.
    found: Vec<(Lint, LintError, bool)>,
}

impl Reader<'_, '_> {
    pub(super) fn error<T>(&self, at: u32, message: impl Into<Cow<'static, str>>) -> LResult<T> {
        Err(LintError::new(self.file, at, message))
    }

    pub(super) fn lint(&mut self, lint: Lint, at: u32, message: impl Into<Cow<'static, str>>) {
        let error = LintError::new(self.file, at, message);
        self.found.push((lint, error, false));
    }

    pub(super) fn is(&self, kinds: Kinds) -> bool {
        self.kind & kinds != 0
    }

    /// What the owner is called in a message.
    pub(super) fn plural(&self) -> &'static str {
        PLURALS[self.kind.trailing_zeros() as usize]
    }

    fn attribute(&mut self, effect: &AttrEffect, item: &AttrItem) -> LResult<()> {
        let (forest, src) = (self.ast.attr_forest(), self.src);
        let at = effect.attr.span.lo;
        let inner = effect.attr.style == Style::Inner;
        let mut segments = item.path.segments(forest, src);
        let Some(name) = segments.next() else {
            return Ok(());
        };
        let second = segments.next();
        if let Some(word) = second {
            return self.tool(at, inner, (name, word));
        }
        let words = match item.input {
            AttrInput::Group(group) => heads(forest, src, group),
            _ => Vec::new(),
        };
        if let AttrInput::Group(group) = item.input
            && forest.node(group).group() != Some(Delim::Paren)
            && is_builtin_attr(name)
            && name != "rustc_dummy"
        {
            return self.error(
                at,
                format!("wrong delimiters of the `{name}` attribute's list"),
            );
        }
        let kind = self.kind;
        let refused = |rule: &Rule| kind & rule.allowed == 0;
        let (rule, full) = match name {
            "repr" => {
                let hints: &[&str] = match item.input {
                    AttrInput::Group(_) if words.is_empty() => &[""],
                    _ => &words,
                };
                let found = hints.iter().find_map(|hint| {
                    let rule = repr_rule(hint).filter(refused)?;
                    Some((rule, format!("repr({hint})")))
                });
                match found {
                    Some(found) => found,
                    None => return Ok(()),
                }
            }
            "doc" => {
                self.attribute_at = at;
                let brackets = effect.attr.span.lo + 2 + u32::from(inner);
                return self.doc(brackets, item);
            }
            _ if !is_builtin_attr(name) => {
                return match self.kind == CRATE && inner {
                    true => self.unknown(at, name),
                    false => Ok(()),
                };
            }
            _ => {
                if self.kind != CALL {
                    self.formed(at, name, item)?;
                }
                self.safety(at, name, item)?;
                self.further(at, name)?;
                match rule(name).filter(refused) {
                    Some(rule) => (rule, name.to_owned()),
                    None => return Ok(()),
                }
            }
        };
        let message = match (rule.allowed == CRATE, inner) {
            (true, true) => format!("`#![{full}]` can only be used at the crate root"),
            (true, false) => {
                format!(
                    "`#[{full}]` is an attribute of the crate, written `#![{full}]` at its root"
                )
            }
            _ => {
                let wanted = match name {
                    "optimize" => ": it can only be applied to functions and closures",
                    "thread_local" => ": `#[thread_local]` requires a static",
                    "used" => ": `#[used]` requires a static definition",
                    _ => "",
                };
                let nodes = self.plural();
                format!("`#[{full}]` attribute cannot be used on {nodes}{wanted}")
            }
        };
        if rule.warns == self.is(rule.except) {
            return self.error(at, message);
        }
        let lint = match name {
            "deprecated" if !self.is(USED_ELSEWHERE) => Lint::UselessDeprecated,
            _ => Lint::UnusedAttributes,
        };
        self.lint(lint, at, message);
        self.found.last_mut().expect("just added").2 = true;
        if name == "repr" && words.is_empty() && self.kind == CALL {
            self.lint(
                Lint::UnusedAttributes,
                at,
                "`#[repr()]` without a hint has no effect",
            );
        }
        Ok(())
    }

    /// An attribute whose path has more than one segment, a tool's.
    fn tool(&mut self, at: u32, inner: bool, (tool, name): (&str, &str)) -> LResult<()> {
        let gate = if inner {
            ("custom_inner_attributes", INNER)
        } else if self.is(EXPRESSIONS) && !self.is_statement() {
            ("stmt_expr_attributes", ON_EXPRESSION)
        } else {
            ("", "")
        };
        if !gate.0.is_empty() && !self.granted(at, gate.0) {
            return self.error(at, gate.1);
        }
        if tool == "diagnostic"
            && let Some(message) = unknown_diagnostic(self.linter, self.file, name)
        {
            self.lint(Lint::UnknownDiagnosticAttributes, at, message);
        }
        if tool == "diagnostic"
            && let Some(rule) = diagnostic_rule(name)
            && self.kind & rule.allowed == 0
        {
            let nodes = self.plural();
            let message = format!("`#[diagnostic::{name}]` attribute cannot be used on {nodes}");
            self.lint(Lint::MisplacedDiagnosticAttributes, at, message);
            self.found.last_mut().expect("just added").2 = true;
        }
        Ok(())
    }

    /// Whether the crate requests `feature` or the macro that wrote `at`
    /// allows it.
    pub(super) fn granted(&self, at: u32, feature: &str) -> bool {
        self.linter.requests(self.file, feature)
            || (self.linter.expanded.state).allows_internal(self.file, at, feature)
    }

    /// Whether the owner is a statement with a `;`, whose attributes need no
    /// feature: the statement directly follows its expression.
    fn is_statement(&self) -> bool {
        let after = self.owner.index() + 1;
        (self.ast.nodes().get(after as usize)).is_some_and(
            |node| matches!(node.kind, Kind::Statement { expr, semi: true } if expr == self.owner),
        )
    }

    /// An attribute of the crate that is no builtin one.
    fn unknown(&self, at: u32, name: &str) -> LResult<()> {
        if self.linter.requests(self.file, "custom_inner_attributes") {
            return Ok(());
        }
        match name {
            "derive" | "test" | "test_case" | "global_allocator" | "bench" => self.error(
                at,
                format!("`{name}` attribute cannot be used at crate level"),
            ),
            _ => self.error(at, format!("cannot find attribute `{name}` in this scope")),
        }
    }

    /// What some attributes say of their owner beside the table.
    fn further(&mut self, at: u32, name: &str) -> LResult<()> {
        match name {
            // No target of this compiler has two of them.
            "instruction_set" => self.error(at, INSTRUCTION_SET),
            "no_link" if !self.is(of(&[On::ExternCrate])) => {
                self.lint(
                    Lint::NoLinkAttributes,
                    at,
                    "use of deprecated `no_link` attribute",
                );
                Ok(())
            }
            "deprecated" if self.is(of(&[On::ImplFn, On::ImplConst, On::ImplTy])) => {
                self.lint(
                    Lint::UnusedAttributes,
                    at,
                    "this `#[deprecated]` has no effect",
                );
                Ok(())
            }
            "inline"
                if self.is(MACRO)
                    && !is_macro_item(self.ast, self.owner)
                    && !mentions(self.ast, self.src, self.owner, "macro_export") =>
            {
                self.error(at, "attribute should be applied to a function or closure")
            }
            "track_caller" if self.is(CLOSURE) => match self.granted(at, "closure_track_caller") {
                true => Ok(()),
                false => self.error(at, "`#[track_caller]` on closures is currently unstable"),
            },
            "track_caller"
                if is_async_body(self.ast, self.owner)
                    && !self.granted(at, "async_fn_track_caller") =>
            {
                self.lint(
                    Lint::UngatedAsyncFnTrackCaller,
                    at,
                    "`#[track_caller]` on async functions is a no-op",
                );
                Ok(())
            }
            "macro_export" if is_macro_item(self.ast, self.owner) => {
                self.lint(
                    Lint::UnusedAttributes,
                    at,
                    "`#[macro_export]` has no effect on `macro` items",
                );
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Reports the first `#[link]` in `attrs` on an `extern "Rust"` block.
    fn linked(&mut self, attrs: &[AttrEffect]) {
        if !self.is(of(&[On::ForeignMod])) || !is_rust_block(self.ast, self.src, self.owner) {
            return;
        }
        let forest = self.ast.attr_forest();
        let link = attrs.iter().find(|effect| {
            matches!(effect.attr.kind, AttrKind::Normal(item)
                if item.path.is_word(forest, self.src, "link"))
        });
        if let Some(link) = link {
            let message = "`#[link]` has no effect on an `extern` block of the Rust ABI";
            self.lint(Lint::UnusedAttributes, link.attr.span.lo, message);
        }
    }

    /// Reports the documentation in `attrs` that is lost: each attribute
    /// and each run of comments. On a macro call rustc counts from the first
    /// attribute on.
    fn documentation(&mut self, attrs: &[AttrEffect]) -> LResult<()> {
        if !self.is(UNDOCUMENTED | PARAM) {
            return Ok(());
        }
        let (forest, src) = (self.ast.attr_forest(), self.src);
        let is_doc = |effect: &AttrEffect| match effect.attr.kind {
            AttrKind::Normal(item) => item.path.is_word(forest, src, "doc"),
            _ => true,
        };
        let is_comment = |effect: &AttrEffect| !matches!(effect.attr.kind, AttrKind::Normal(_));
        if self.is(PARAM) {
            return match attrs.iter().find(|effect| is_comment(effect)) {
                Some(effect) => self.error(effect.attr.span.lo, ON_PARAMETER),
                None => Ok(()),
            };
        }
        let call = self.kind == CALL;
        let mut from = None;
        for (at, effect) in attrs.iter().enumerate() {
            let next = attrs.get(at + 1);
            let lo = effect.attr.span.lo;
            if call {
                let first = *from.get_or_insert(lo);
                if is_doc(effect) && !next.is_some_and(is_doc) {
                    self.lint(Lint::UnusedDocComments, first, "unused doc comment");
                }
                continue;
            }
            if !is_doc(effect) {
                continue;
            }
            if is_comment(effect) && next.is_some_and(is_comment) {
                from.get_or_insert(lo);
                continue;
            }
            let first = from.take().unwrap_or(lo);
            self.lint(Lint::UnusedDocComments, first, "unused doc comment");
        }
        Ok(())
    }
}
