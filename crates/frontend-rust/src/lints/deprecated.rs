//! `deprecated` at the uses that a rustc command line's crate has, once it
//! is typed: rustc's stability pass over the paths and its type checker's
//! reports of members and fields.
//!
//! A path is reported at its last name: a type, a trait, a constant, a
//! constructor or a variant, in a signature, an expression or a pattern. A
//! path whose end belongs to a type is two uses, the type and then the
//! member at the path's start; one through a trait is the member's alone.
//! A method is reported at its name in the call. A field, which inherits the
//! deprecation of its struct or variant as every declaration does, is
//! reported where an expression selects it, a struct expression gives it a
//! value or a pattern matches it.
//!
//! What a derive wrote is not reported: whoever derives for a deprecated
//! type uses nothing. Imports have a pass of their own
//! ([`deprecation::check_imports`]).

use super::{LResult, Lint, LintError, Linter};
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, Target, node_key, walk};
use crate::syntax::{Ast, ItemKind, Kind, NodeId, PatFlavor};
use crate::sysroot::deprecation::{self, DEFAULT_NOTE, Deprecations};
use crate::types::{Fact, Typed, ty::TyKind};

/// A use to report: its file and offset, its node and the declaration, or
/// the field with its note.
struct Use<'n> {
    file: u32,
    offset: u32,
    node: NodeId,
    what: What<'n>,
}

enum What<'n> {
    Def(u32),
    Field(u32, &'n str),
}

/// The deprecated declarations of the crate and its graph, one bit each.
struct Marks(Vec<u64>);

impl Marks {
    fn of(k: &Crate, deprecations: &Deprecations) -> Marks {
        let mut bits = vec![0u64; k.defs.len().div_ceil(64)];
        let mut mark = |def: u32| bits[def as usize / 64] |= 1 << (def % 64);
        for (c, krate) in k.imported.graph.crates.iter().enumerate() {
            for &(ordinal, _) in &krate.deprecated {
                mark(k.imported.def_of(c as u32, ordinal));
            }
        }
        deprecations.inherited().for_each(mark);
        Marks(bits)
    }

    fn has(&self, def: u32) -> bool {
        (self.0.get(def as usize / 64)).is_some_and(|word| word & (1 << (def % 64)) != 0)
    }
}

/// Reports the uses of deprecated declarations, in source order.
pub fn check(linter: &mut Linter<'_>, typed: &Typed, found: Option<&Deprecations>) -> LResult<()> {
    let Some(deprecations) = found.filter(|_| linter.expanded.state.config.session.is_some())
    else {
        return Ok(());
    };
    let k = linter.k;
    let marks = Marks::of(k, deprecations);
    let mut uses = Vec::new();
    paths(linter, typed, &marks, &mut uses);
    methods(k, typed, &marks, &mut uses);
    let fields = fields(linter, typed, deprecations)?;
    if !fields.is_empty() {
        selected(linter, typed, &fields, &mut uses);
    }
    uses.sort_by_key(|u| (u.file, u.offset, u.node.index()));
    for u in uses {
        if linter.expanded.state.in_derive(u.file, u.offset) {
            continue;
        }
        let site = linter.item_around(u.file, u.node);
        let note = match u.what {
            What::Def(def) => deprecations.use_note(k, def, site),
            What::Field(owner, note) => {
                (owner == NONE || !deprecations.same_origin(owner, site)).then_some(note)
            }
        };
        let Some(note) = note else {
            continue;
        };
        let levels = linter.levels_around(u.file, u.node)?;
        let error = LintError::new(u.file, u.offset, deprecation::message(note));
        linter.report(&levels, Lint::Deprecated, error)?;
    }
    Ok(())
}

/// Whether a path that names `def` uses it: parameters and locals, `Self`
/// and modules have no deprecation of their own there.
fn is_used(k: &Crate, def: u32) -> bool {
    !matches!(
        k.defs[def as usize].kind,
        DefKind::Module
            | DefKind::Generic
            | DefKind::Local
            | DefKind::Parameter
            | DefKind::SelfType
            | DefKind::Label
            | DefKind::Lifetime
    )
}

/// The uses that paths make.
fn paths(linter: &mut Linter<'_>, typed: &Typed, marks: &Marks, uses: &mut Vec<Use<'_>>) {
    let k = linter.k;
    // The deprecated ends of the paths that name resolution followed whole.
    let mut whole: FxMap<u64, ()> = FxMap::default();
    for r in &k.refs {
        let (def, resolved) = match r.target {
            Target::Def(def) => (def, true),
            Target::Associated(def) => (def, false),
            _ => continue,
        };
        if !marks.has(def) || !is_used(k, def) {
            continue;
        }
        let node = NodeId::from_index(r.node);
        let key = node_key(r.file, r.node);
        if resolved && whole.insert(key, ()).is_some() {
            continue;
        }
        let ast = &k.files[r.file as usize].ast;
        let mut used = (def, node, last_name(ast, node, usize::from(!resolved)));
        // A member's path through its trait names the member alone.
        if k.defs[def as usize].kind == DefKind::Trait {
            if !resolved {
                continue;
            }
            let parent = linter.parent_of(r.file, node);
            if parent != NONE
                && let parent = NodeId::from_index(parent)
                && let Kind::Qualified {
                    trait_path, rest, ..
                } = ast.node(parent).kind
                && trait_path == Some(node)
            {
                match associated_type(linter, (r.file, rest), def) {
                    Some((member, at)) => used = (member, parent, at),
                    None => continue,
                }
            }
        }
        let (def, node, offset) = used;
        uses.push(Use {
            file: r.file,
            offset,
            node,
            what: What::Def(def),
        });
    }
    // The ends that typing found.
    for (file, node, _, def) in typed.refs() {
        if !marks.has(def) || !is_used(k, def) || whole.contains_key(&node_key(file, node)) {
            continue;
        }
        let ast = &k.files[file as usize].ast;
        let node = NodeId::from_index(node);
        let through_trait = match ast.node(node).kind {
            Kind::Qualified { trait_path, .. } => trait_path.is_some(),
            _ => false,
        };
        let offset = match through_trait {
            true => last_name(ast, node, 0),
            false => ast.node(node).span.lo,
        };
        uses.push(Use {
            file,
            offset,
            node,
            what: What::Def(def),
        });
    }
}

/// The associated type of trait `def` that `rest`, what follows a
/// `<TYPE as TRAIT>` in unit `file`, names, and where: typing keeps no
/// reference to it.
fn associated_type(
    linter: &Linter<'_>,
    (file, rest): (u32, NodeId),
    def: u32,
) -> Option<(u32, u32)> {
    let k = linter.k;
    let source = &k.files[file as usize];
    let at = first_name(&source.ast, rest);
    let span = source.ast.node(at).span;
    let name = k
        .names
        .find(source.text[span.range()].trim_start_matches("r#"))?;
    let member = k.binding(k.defs[def as usize].members, Ns::Type, name)?.def;
    Some((member, span.lo))
}

/// Where the last name of path `node` is, or the one `skip` before it.
fn last_name(ast: &Ast, mut node: NodeId, skip: usize) -> u32 {
    loop {
        node = match ast.node(node).kind {
            Kind::Path { segments, .. } => match ast.list(segments).iter().rev().nth(skip) {
                Some(&raw) => NodeId::from_index(raw),
                None => return ast.node(node).span.lo,
            },
            Kind::Applied { base, .. } => base,
            Kind::Qualified { rest, .. } => rest,
            _ => return ast.node(node).span.lo,
        };
    }
}

fn first_name(ast: &Ast, mut node: NodeId) -> NodeId {
    loop {
        node = match ast.node(node).kind {
            Kind::Path { segments, .. } if !ast.list(segments).is_empty() => {
                NodeId::from_index(ast.list(segments)[0])
            }
            Kind::Applied { base, .. } => base,
            _ => return node,
        };
    }
}

/// The method calls.
fn methods(k: &Crate, typed: &Typed, marks: &Marks, uses: &mut Vec<Use<'_>>) {
    for &(key, fact) in &typed.facts {
        let Fact::Method { callee, .. } = fact else {
            continue;
        };
        let TyKind::FnItem { def, .. } = typed.types.kind(callee) else {
            continue;
        };
        if !marks.has(def) {
            continue;
        }
        let (file, node) = ((key >> 32) as u32, NodeId::from_index(key as u32));
        let ast = &k.files[file as usize].ast;
        let offset = match ast.node(node).kind {
            Kind::MethodCall(id) => ast.method(id).name.lo,
            Kind::GenericMethodCall { method, .. } => ast.node(method).span.lo,
            // An operator's or a dereference's.
            _ => continue,
        };
        uses.push(Use {
            file,
            offset,
            node,
            what: What::Def(def),
        });
    }
}

/// A deprecated field: the definition it has its deprecation of, itself
/// ([`NONE`]) or its struct or variant, and the note.
type Fields = FxMap<u32, (u32, Box<str>)>;

/// The crate's deprecated fields, and those of the deprecated structs and
/// variants of other crates, whose metadata states no field's own.
fn fields(linter: &Linter<'_>, typed: &Typed, deprecations: &Deprecations) -> LResult<Fields> {
    let k = linter.k;
    let mut out = Fields::default();
    let written: Vec<bool> = (k.files.iter())
        .map(|source| source.text.contains("deprecated"))
        .collect();
    for (&def, &at) in &typed.adts.variant_of {
        let d = &k.defs[def as usize];
        let variant = &typed.adts.variants[at as usize];
        if d.ns != Ns::Type || variant.count == 0 {
            continue;
        }
        if d.file == NONE {
            if let Some(note) = k.imported.deprecation(def) {
                let note = note.unwrap_or(DEFAULT_NOTE);
                let fields = variant.first..variant.first + variant.count;
                out.extend(fields.map(|field| (field, (def, note.into()))));
            }
            continue;
        }
        let whole = (deprecations.of(def))
            .filter(|(_, deprecation)| deprecation.in_effect)
            .map(|(_, deprecation)| deprecation.note.as_deref().unwrap_or(DEFAULT_NOTE));
        if !written[d.file as usize] && whole.is_none() {
            continue;
        }
        let source = &k.files[d.file as usize];
        let ast = &source.ast;
        let list = match ast.node(NodeId::from_index(d.node)).kind {
            Kind::Variant(id) => ast.variant(id).fields,
            Kind::Item(id) => match ast.item(id).kind {
                ItemKind::Struct { fields, .. } | ItemKind::Union { fields, .. } => fields,
                _ => continue,
            },
            _ => continue,
        };
        let active = (ast.list(list).iter())
            .map(|&raw| NodeId::from_index(raw))
            .filter(|&node| walk::active(ast, &source.configured, node).is_some());
        for (ordinal, node) in active.enumerate() {
            let own = match deprecation::mentions(ast, &source.text, node) {
                true => {
                    let attrs = linter.node_attrs(d.file, node)?;
                    let state = &linter.expanded.state;
                    deprecation::of_attrs(state, (ast, &source.text), d.file, &attrs)
                }
                false => None,
            };
            let note = match &own {
                Some(own) if own.in_effect => own.note.as_deref().unwrap_or(DEFAULT_NOTE),
                Some(_) => continue,
                None => match whole {
                    Some(note) => note,
                    None => continue,
                },
            };
            let owner = if own.is_some() { NONE } else { def };
            out.insert(variant.first + ordinal as u32, (owner, note.into()));
        }
    }
    Ok(out)
}

/// The fields that expressions select and struct expressions and patterns
/// name.
fn selected<'n>(
    linter: &mut Linter<'_>,
    typed: &Typed,
    fields: &'n Fields,
    uses: &mut Vec<Use<'n>>,
) {
    let k = linter.k;
    for &(key, fact) in &typed.facts {
        let Fact::Field(field) = fact else {
            continue;
        };
        let Some((owner, note)) = fields.get(&field) else {
            continue;
        };
        let (file, node) = ((key >> 32) as u32, NodeId::from_index(key as u32));
        let ast = &k.files[file as usize].ast;
        // An element of a tuple is numbered as a field is.
        let nominal = match ast.node(node).kind {
            Kind::Field { value, name } => {
                let name = &k.files[file as usize].text[name.range()];
                !name.starts_with(|c: char| c.is_ascii_digit())
                    || selects(typed, (file, node, value), field)
            }
            // rustc does not look at the fields that a literal gives a variant.
            Kind::FieldInit { .. } => !in_enum(typed, field),
            Kind::PatternField { .. } => true,
            _ => {
                let mut at = linter.parent_of(file, node);
                while at != NONE
                    && let Kind::Attributed { .. } = ast.node(NodeId::from_index(at)).kind
                {
                    at = linter.parent_of(file, NodeId::from_index(at));
                }
                at != NONE
                    && matches!(
                        ast.node(NodeId::from_index(at)).kind,
                        Kind::StructPattern { .. }
                            | Kind::Pattern {
                                flavor: PatFlavor::Variant,
                                ..
                            }
                    )
            }
        };
        if nominal {
            uses.push(Use {
                file,
                offset: ast.node(node).span.lo,
                node,
                what: What::Field(*owner, note),
            });
        }
    }
}

/// Whether field `field` is an enum's.
fn in_enum(typed: &Typed, field: u32) -> bool {
    let mut variants = typed.adts.variants.iter();
    (variants.find(|v| (v.first..v.first + v.count).contains(&field)))
        .is_some_and(|v| typed.adts.adts[v.adt as usize].is_enum)
}

/// Whether field expression `node`, `value.N`, selects field `field` of a
/// tuple struct, behind dereferences or not: a tuple's element has a small
/// number of its own.
fn selects(typed: &Typed, (file, node, value): (u32, NodeId, NodeId), field: u32) -> bool {
    let key = node_key(file, node.index());
    let facts = &typed.facts[typed.facts.partition_point(|f| f.0 < key)..];
    let facts = &facts[..facts.partition_point(|f| f.0 == key)];
    let mut steps = facts.iter().filter_map(|&(_, fact)| match fact {
        Fact::DerefStep { signature, .. } => match typed.types.kind(signature) {
            TyKind::Function { result, .. } => Some(result),
            _ => None,
        },
        _ => None,
    });
    let mut ty = typed.node_types[file as usize][value.index() as usize];
    while ty != NONE {
        ty = match typed.types.kind(ty) {
            TyKind::Reference { referent, .. } => referent,
            TyKind::Adt { def, targs, .. } => {
                let own = typed.adts.of_def.get(&def).is_some_and(|&adt| {
                    let first = typed.adts.adts[adt as usize].first;
                    let variant = &typed.adts.variants[first as usize];
                    (variant.first..variant.first + variant.count).contains(&field)
                });
                if own {
                    return true;
                }
                // A box's content needs no call.
                let content = || typed.types.list(targs).first().copied();
                steps.next_back().or_else(content).unwrap_or(NONE)
            }
            _ => return false,
        };
    }
    false
}
