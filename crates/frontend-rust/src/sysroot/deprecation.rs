//! Deprecation: `#[deprecated]` declarations and macros, and the
//! `deprecated` lint (warn by default) at their uses.
//!
//! An attribute (a word, `= "note"`, or a list of `since = ".."` and
//! `note = ".."`) is in effect unless its `since` is `"TBD"` (rustc's
//! `DeprecatedSince::Future`) or, in a `staged_api` crate, a version
//! later than 1.101.0. A definition without one inherits its nearest lint
//! parent's (module, impl or trait block, enum, function: rustc's
//! annotator). A published declaration's travels in metadata (version
//! 17, [`crate::metadata::macros`]); a re-export's own attribute does
//! not, so the target's policy stays in force.
//!
//! The reference reports a use where its phase meets it:
//! - a deprecated macro's invocation while expansion resolves it, at its
//!   path: `use of deprecated macro: NOTE` ([`crate::expand`]);
//! - each single (not glob) import binding of a deprecated declaration
//!   (a macro's included), in import order, at the import's leaf, after
//!   the feature checks and before the item attribute contracts,
//!   fulfilling an `expect` over it ([`check_imports`]); for a rustc
//!   command line also each glob of a deprecated module or enum;
//! - each value path naming a deprecated declaration (a function,
//!   constant, static, constructor or variant, an associated item through
//!   its type or trait included) and each call of a deprecated method, at
//!   its name, as typing resolves it, before that body's later typing
//!   errors ([`crate::types`]); a type or a field is not linted. The
//!   crate of a rustc command line has rustc's uses instead, those of
//!   types and fields too ([`crate::lints::deprecated`]).
//!
//! A missing note reads `use of deprecated declaration`. A use inside an
//! item that inherits the same deprecation (a deprecated module's own
//! items) is not reported unless the crate is staged. Both lint levels
//! follow the use's attributes and `--cap-lints`.

use crate::attr::{AttrInput, AttrKind};
use crate::configuration::AttrEffect;
use crate::expand::State;
use crate::expand::values::is_open;
use crate::lexer::Punct;
use crate::lints::docattrs::names_deprecated;
use crate::lints::{LResult, Lint, LintError, Linter};
use crate::names::imports::ImportKind;
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, Origin, ScopeKind};
use crate::syntax::{Ast, NodeId};
use crate::tree::ident_name;
use crate::types::foreign::UnsafeLint;

/// A note's text when the attribute has none (the reference's).
pub const DEFAULT_NOTE: &str = "use of deprecated declaration";

/// One `#[deprecated]` attribute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deprecation {
    pub note: Option<Box<str>>,
    pub in_effect: bool,
    /// The attribute's offset in its file.
    pub at: u32,
    /// The token nodes of a note that is yet to expand
    /// ([`crate::expand::values`]).
    pub late: Option<(u32, u32)>,
}

/// The first `#[deprecated]` among `effects` of unit `file`, whose syntax
/// and text are `ast` and `src`.
pub fn of_attrs(
    state: &State,
    (ast, src): (&Ast, &str),
    file: u32,
    effects: &[AttrEffect],
) -> Option<Deprecation> {
    let forest = ast.attr_forest();
    effects.iter().find_map(|effect| match effect.attr.kind {
        AttrKind::Normal(item) if item.path.is_word(forest, src, "deprecated") => {
            Some(Deprecation {
                at: effect.attr.span.lo,
                ..parse(state, (ast, src), file, item.input)
            })
        }
        _ => None,
    })
}

fn parse(state: &State, (ast, src): (&Ast, &str), file: u32, input: AttrInput) -> Deprecation {
    let forest = ast.attr_forest();
    let string = |first, after| state.attr_string(ast, src, file, (first, after));
    let mut note = None;
    let mut since = None;
    let mut late = None;
    match input {
        AttrInput::Word => {}
        AttrInput::Value { first, after } => {
            note = string(first, after);
            late = note.is_none().then_some((first, after));
        }
        AttrInput::Group(group) => {
            let children = forest.children(group);
            let mut start = children.start;
            while start < children.end {
                let end = forest.find_sibling(start, children.end, Punct::Comma);
                let key = ident_name(src, forest.node(start)).map(|(name, _)| name);
                let value = (end > start + 2 && forest.node(start + 1).is_punct(Punct::Eq))
                    .then(|| string(start + 2, end))
                    .flatten();
                match (key, value) {
                    (Some("note"), Some(value)) => note = Some(value),
                    (Some("since"), Some(value)) => since = Some(value),
                    _ => {}
                }
                start = end + 1;
            }
        }
    }
    let in_effect = match since.as_deref() {
        Some("TBD") => false,
        Some(version) if state.staged => version_in_effect(version),
        _ => true,
    };
    Deprecation {
        note: note.map(String::into_boxed_str),
        in_effect,
        at: 0,
        late,
    }
}

const UNIQUE: &str = "deprecated requires unique named string arguments";
const UNSUPPORTED: &str = "unsupported deprecated argument";
const STRING: &str = "attribute requires a string literal";
const COMMAS: &str = "deprecated arguments require commas";
/// The suggestion gate's error, which the reference reports at the raw
/// unit offset (`deprecation-suggestion/macro-allowance`).
pub const SUGGESTION: &str = "deprecation suggestion requires deprecated_suggestion";

/// Checks the `#[deprecated]` attributes among `effects` as collection
/// reaches their node (the reference parses them before resolving
/// imports or expanding the node's later invocations): one per node, a
/// word, a `= "note"` string or a list of distinct `note`, `since` (and, with
/// `deprecated_suggestion`, `suggestion`) string arguments; a staged
/// crate's has a `since` version (two or three numbers,
/// `CURRENT_RUSTC_VERSION` or `TBD`) and a note. The error's offset is
/// the attribute's, a suggestion's at its name.
pub fn validate(
    state: &State,
    (ast, src): (&Ast, &str),
    file: u32,
    effects: &[AttrEffect],
) -> Result<(), (u32, &'static str)> {
    let forest = ast.attr_forest();
    let string = |first, after| state.attr_string(ast, src, file, (first, after));
    let (suggestion, staged) = (state.deprecated_suggestion, state.staged);
    let mut seen = false;
    for effect in effects {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        if !item.path.is_word(forest, src, "deprecated") {
            continue;
        }
        let at = effect.attr.span.lo;
        if item.safety == crate::attr::Safety::Unsafe {
            return Err((at, "deprecated is not an unsafe attribute"));
        }
        if std::mem::replace(&mut seen, true) {
            return Err((at, "duplicate deprecated attribute"));
        }
        let group = match item.input {
            AttrInput::Word if staged => return Err((at, STAGED_SINCE)),
            AttrInput::Word => continue,
            // `#[deprecated = "note"]`: a string note, no `since`.
            AttrInput::Value { first, after } => {
                // Another value is checked once it has expanded.
                if string(first, after).is_none() && !is_open(forest, first, after) {
                    return Err((at, STRING));
                }
                if staged {
                    return Err((at, STAGED_SINCE));
                }
                continue;
            }
            AttrInput::Group(group) => group,
        };
        let children = forest.children(group);
        let mut keys: [bool; 3] = [false; 3];
        let mut since_valid = true;
        let mut suggested = None;
        let mut start = children.start;
        while start < children.end {
            let end = forest.find_sibling(start, children.end, Punct::Comma);
            if end > start {
                let Some((key, _)) = ident_name(src, forest.node(start)) else {
                    return Err((at, UNSUPPORTED));
                };
                if end == start + 1 || !forest.node(start + 1).is_punct(Punct::Eq) {
                    return Err((at, UNIQUE));
                }
                let slot = match key {
                    "since" => 0,
                    "note" => 1,
                    "suggestion" => {
                        suggested.get_or_insert(forest.node(start).span.lo);
                        2
                    }
                    _ => return Err((at, UNSUPPORTED)),
                };
                if std::mem::replace(&mut keys[slot], true) {
                    return Err((at, UNIQUE));
                }
                // One literal, a negative number's sign included.
                let value = start + 2;
                let mut after = if value < end {
                    forest.node(value).after
                } else {
                    value
                };
                if value < end
                    && forest.node(value).is_punct(Punct::Minus)
                    && after < end
                    && forest.node(after).group().is_none()
                {
                    after += 1;
                }
                if after < end {
                    return Err((at, COMMAS));
                }
                let Some(text) = string(value, after) else {
                    return Err((at, STRING));
                };
                if slot == 0 {
                    since_valid = staged_version(&text);
                }
            }
            start = end + 1;
        }
        if staged {
            match keys {
                [false, ..] => return Err((at, STAGED_SINCE)),
                _ if !since_valid => {
                    return Err((
                        at,
                        "staged deprecation requires a valid version or exact TBD",
                    ));
                }
                [_, false, _] => return Err((at, "staged deprecation requires its note field")),
                _ => {}
            }
        }
        if let (Some(name), false) = (suggested, suggestion) {
            return Err((name, SUGGESTION));
        }
    }
    Ok(())
}

const STAGED_SINCE: &str = "staged deprecation requires its since field";

/// A staged `since`: two or three numbers, `CURRENT_RUSTC_VERSION` or
/// exactly `TBD`.
fn staged_version(text: &str) -> bool {
    let numbers = text
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    matches!(text, "TBD" | "CURRENT_RUSTC_VERSION")
        || numbers && matches!(text.split('.').count(), 2 | 3)
}

/// Whether a staged crate's `since` version is not after 1.101.0; an
/// invalid version is in effect (rustc's `DeprecatedSince::Err`).
fn version_in_effect(version: &str) -> bool {
    use crate::configuration::{RELEASE, release};
    version == "CURRENT_RUSTC_VERSION" || release(version).is_none_or(|since| since <= RELEASE)
}

/// Whether attributed node `node` lists a `deprecated` attribute, or a
/// `cfg_attr` that may expand to one: a peek at the attribute names.
pub fn mentions(ast: &Ast, src: &str, node: NodeId) -> bool {
    crate::expand::attrs::mentions(ast, src, node, "deprecated")
}

/// A crate's deprecated definitions.
#[derive(Clone, Debug, Default)]
pub struct Deprecations {
    /// `#![feature(staged_api)]`.
    pub staged: bool,
    /// Each definition with its own attribute.
    own: FxMap<u32, Deprecation>,
    /// The file of each own attribute.
    files: FxMap<u32, u32>,
    /// Each deprecated definition's origin: itself or the nearest lint
    /// parent with an attribute.
    origin: FxMap<u32, u32>,
}

impl Deprecations {
    /// The deprecation applying to local definition `def` and the
    /// definition that carries it.
    pub fn of(&self, def: u32) -> Option<(u32, &Deprecation)> {
        let &origin = self.origin.get(&def)?;
        Some((origin, &self.own[&origin]))
    }

    /// Every definition that a deprecation applies to.
    pub fn inherited(&self) -> impl Iterator<Item = u32> + '_ {
        self.origin.keys().copied()
    }

    /// Whether one declaration carries the deprecation of `a` and of `b`.
    pub fn same_origin(&self, a: u32, b: u32) -> bool {
        let origin = |def| self.origin.get(def);
        origin(&a).is_some() && origin(&a) == origin(&b)
    }

    /// The note a use of `def` reports, when the declaration is
    /// deprecated in effect: a local one's own or inherited, an imported
    /// one's published deprecation. `site` is the definition whose syntax
    /// holds the use; one inheriting the same deprecation is exempt
    /// unless the crate is staged.
    pub fn use_note<'a>(&'a self, k: &'a Crate, def: u32, site: u32) -> Option<&'a str> {
        if let Some(note) = k.imported.deprecation(def) {
            return Some(note.unwrap_or(DEFAULT_NOTE));
        }
        let (origin, deprecation) = self.of(def)?;
        if !deprecation.in_effect
            || (!self.staged && site != NONE && self.of(site).is_some_and(|(o, _)| o == origin))
        {
            return None;
        }
        Some(deprecation.note.as_deref().unwrap_or(DEFAULT_NOTE))
    }

    /// Whether the crate has a deprecated declaration.
    pub fn has_own(&self) -> bool {
        !self.own.is_empty()
    }

    /// The first own attribute, by file and offset.
    pub fn first_attr(&self) -> Option<(u32, u32)> {
        self.own
            .iter()
            .map(|(def, d)| (self.files[def], d.at))
            .min()
    }

    /// The published deprecations in effect, by definition.
    pub fn in_effect(&self, def: u32) -> Option<Option<&str>> {
        let (_, deprecation) = self.of(def)?;
        deprecation.in_effect.then_some(deprecation.note.as_deref())
    }
}

/// The definitions whose attributes are read: items, not locals.
fn is_item(kind: DefKind) -> bool {
    !matches!(
        kind,
        DefKind::Local
            | DefKind::Parameter
            | DefKind::Generic
            | DefKind::Label
            | DefKind::Lifetime
            | DefKind::Macro
    )
}

/// Reads every item's `#[deprecated]` and assigns each definition its
/// nearest.
pub fn collect(linter: &Linter<'_>, staged: bool) -> LResult<Deprecations> {
    let k = linter.k;
    let mut out = Deprecations {
        staged,
        ..Deprecations::default()
    };
    let named = names_deprecated(linter);
    if !named.contains(&true) {
        return Ok(out);
    }
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        if d.file == NONE || !is_item(d.kind) || k.imported.contains(def) {
            continue;
        }
        // (A module may have the attribute in a file of its own.)
        if d.kind != DefKind::Module && !named[d.file as usize] {
            continue;
        }
        let source = &k.files[d.file as usize];
        let wrapped = linter
            .wrapper(d.file, d.node)
            .is_some_and(|w| mentions(&source.ast, &source.text, w));
        let module_file = (d.kind == DefKind::Module)
            .then(|| linter.module_file(def))
            .flatten();
        let inner = module_file.is_some_and(|f| {
            mentions(
                &k.files[f as usize].ast,
                &k.files[f as usize].text,
                k.files[f as usize].ast.root(),
            )
        });
        let root =
            def == k.root_def && mentions(&k.files[0].ast, &k.files[0].text, k.files[0].ast.root());
        if !(wrapped || inner || root) {
            continue;
        }
        // A module file's inner attributes are read from that file,
        // after its `mod` item's.
        let (own, inner) = linter.item_attr_files(def)?;
        let own_file = if def == k.root_def { 0 } else { d.file };
        let of_file = |file: u32, attrs: &[AttrEffect]| {
            let source = &k.files[file as usize];
            let state = &linter.expanded.state;
            of_attrs(state, (&source.ast, &source.text), file, attrs)
                .map(|deprecation| (deprecation, file))
        };
        let found = of_file(own_file, &own)
            .or_else(|| inner.and_then(|(file, attrs)| of_file(file, &attrs)));
        if let Some((deprecation, file)) = found {
            out.own.insert(def, deprecation);
            out.files.insert(def, file);
        }
    }
    if out.own.is_empty() {
        return Ok(out);
    }
    // Each definition's nearest attribute, along its lint parents.
    let mut memo: Vec<u32> = vec![u32::MAX; k.defs.len()];
    let mut path = Vec::new();
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        if d.file == NONE || !is_item(d.kind) {
            continue;
        }
        let mut at = def;
        let found = loop {
            if at == NONE {
                break NONE;
            }
            if memo[at as usize] != u32::MAX {
                break memo[at as usize];
            }
            if out.own.contains_key(&at) {
                break at;
            }
            path.push(at);
            at = if at == k.root_def {
                NONE
            } else {
                linter.lint_parent(at)
            };
        };
        if out.own.contains_key(&at) {
            memo[at as usize] = at;
        }
        for step in path.drain(..) {
            memo[step as usize] = found;
        }
        if found != NONE {
            out.origin.insert(def, found);
        }
    }
    Ok(out)
}

/// The message of a deprecated declaration's use.
pub fn message(note: &str) -> String {
    format!("use of deprecated declaration: {note}")
}

/// The message of a deprecated macro's use.
pub fn macro_message(note: Option<&str>) -> String {
    format!("use of deprecated macro: {}", note.unwrap_or(DEFAULT_NOTE))
}

/// The members' scopes of the graph's deprecated declarations.
fn deprecated_scopes(k: &Crate) -> FxMap<u32, u32> {
    let crates = k.imported.graph.crates.iter().enumerate();
    crates
        .flat_map(|(c, krate)| (krate.deprecated.iter()).map(move |d| (c as u32, d.0)))
        .map(|(c, ordinal)| k.imported.def_of(c, ordinal))
        .map(|def| (k.defs[def as usize].members, def))
        .filter(|&(scope, _)| scope != NONE)
        .collect()
}

/// Reports each single import binding of a deprecated declaration, in
/// import order (a nested group's leaves in order, a leaf's type binding
/// before its value binding), at the levels of its lint chain.
pub fn check_imports(linter: &mut Linter<'_>, deprecations: &Deprecations) -> LResult<()> {
    let (k, state) = (linter.k, &linter.expanded.state);
    if !any(k, deprecations) && !state.any_deprecated_macro() {
        return Ok(());
    }
    let mut uses: Vec<(u32, u8, &str)> = Vec::new();
    // For a rustc command line a glob uses the module or enum it names.
    let hosted = state.config.session.is_some();
    let mut library: Option<FxMap<u32, u32>> = None;
    for (id, import) in k.imports.iter().enumerate().filter(|_| hosted) {
        let source = k.import_sources.get(id).map_or(NONE, |s| s.0);
        if import.kind != ImportKind::Glob || source == NONE {
            continue;
        }
        let scope = &k.scopes[source as usize];
        let def = match scope.owner {
            _ if scope.kind == ScopeKind::Library => {
                let deprecated = library.get_or_insert_with(|| deprecated_scopes(k));
                deprecated.get(&source).map_or(NONE, |&def| def)
            }
            NONE if scope.module != NONE => k.modules[scope.module as usize].def,
            owner => owner,
        };
        let site = linter.scope_owner(import.scope);
        if def != NONE
            && let Some(note) = deprecations.use_note(k, def, site)
        {
            uses.push((id as u32, 0, note));
        }
    }
    for &at in &k.import_bindings {
        let b = &k.bindings[at as usize];
        if b.origin != Origin::Import || b.import == NONE {
            continue;
        }
        let import = &k.imports[b.import as usize];
        if import.kind == ImportKind::Glob {
            continue;
        }
        let note = match b.ns {
            Ns::Macro if hosted && state.is_procedural(b.def) => None,
            Ns::Macro => state
                .macro_deprecation(b.def)
                .map(|note| note.unwrap_or(DEFAULT_NOTE)),
            _ => deprecations.use_note(k, b.def, linter.scope_owner(import.scope)),
        };
        if let Some(note) = note {
            uses.push((b.import, u8::from(b.ns == Ns::Value), note));
        }
    }
    uses.sort_unstable_by_key(|&(import, ns, _)| (import, ns));
    for (import, _, note) in uses {
        let import = &k.imports[import as usize];
        let levels = linter.chain_levels(import.lint);
        let error = LintError::new(import.file, import.offset, message(note));
        linter.report(&levels, Lint::Deprecated, error)?;
    }
    Ok(())
}

/// The reporter of the value paths and method calls typing reaches (in
/// body order).
pub struct Reporter<'a> {
    deprecations: &'a Deprecations,
    /// The latest reported body's node parents.
    bodies: crate::lints::unsafeops::Bodies,
    /// For a rustc command line, the uses so far: once the crate is typed
    /// it has a pass of its own ([`crate::lints::deprecated`]), and these
    /// are reported when an error ends typing.
    held: Option<Vec<(UnsafeLint, u32)>>,
}

impl<'a> Reporter<'a> {
    pub fn new(deprecations: &'a Deprecations, holds: bool) -> Reporter<'a> {
        Reporter {
            deprecations,
            bodies: Default::default(),
            held: holds.then(Vec::new),
        }
    }

    /// Reports the uses held, once an error has ended typing.
    #[cold]
    pub fn finish(mut self, linter: &mut Linter<'_>) {
        for (site, target) in self.held.take().unwrap_or_default() {
            if !linter.expanded.state.in_derive(site.file, site.offset) {
                // That error is the compilation's.
                let _ = self.report(linter, &site, target);
            }
        }
    }

    /// Reports `site` naming `target` when the declaration is deprecated in
    /// effect, at the levels of the site's node.
    pub fn report(
        &mut self,
        linter: &mut Linter<'_>,
        site: &UnsafeLint,
        target: u32,
    ) -> LResult<()> {
        let Some(note) = self.deprecations.use_note(linter.k, target, site.def) else {
            return Ok(());
        };
        if let Some(held) = &mut self.held {
            held.push((*site, target));
            return Ok(());
        }
        let error = LintError::new(site.file, site.offset, message(note));
        let levels = crate::lints::unsafeops::site_levels(linter, &mut self.bodies, site)?;
        linter.report(&levels, Lint::Deprecated, error)
    }
}

/// Whether any declaration of the crate or its graph is deprecated.
pub fn any(k: &Crate, deprecations: &Deprecations) -> bool {
    deprecations.has_own()
        || k.imported
            .graph
            .crates
            .iter()
            .any(|c| !c.deprecated.is_empty())
}

/// Why a library outside the source cores cannot publish: a deprecation
/// travels in a source core's metadata only (the reference's profile).
pub const TRANSPORT: &str =
    "deprecation declaration transport is not implemented for this metadata profile";
