//! The native libraries a crate links: those that the `#[link]` attributes
//! of its external blocks name, with the kind and the modifiers that say
//! how, and what the command line's `-l` adds or changes.

use super::linkage::IMPORT_MODULE;
use super::{LResult, LintError, Linter, elements};
use crate::attr::{Attr, AttrInput, AttrKind};
use crate::lexer::{Punct, Token, TokenKind};
use crate::literal::Literal;
use crate::metadata::link::{Import, NativeLibrary};
use crate::names::{DefKind, FxMap};
use crate::session::Passed;
use crate::syntax::{self, ItemKind, NodeId};
use crate::tree::{Delim, Forest, NodeKind, ident_name};
use std::borrow::Cow;

pub const LINK_CFG_GATE: &str = "conditional native links require the link_cfg crate feature";
const FORM: &str = "malformed `link` attribute input";
const NAMELESS: &str = "`#[link]` attribute requires a `name = \"string\"` argument";
const EMPTY: &str = "link name must not be empty";
const NUL: &str = "link name may not contain null characters";
const FRAMEWORK: &str = "link kind `framework` is only supported on Apple targets";
const RAW_DYLIB: &str = "link kind `raw-dylib` is only supported on Windows targets";
const LINK_ARG: &str = "link kind `link-arg` is unstable";
const IMPORT_NAME: &str = "import name type is only supported on x86";
const AS_NEEDED: &str = "linking modifier `as-needed` is unstable";
const AS_NEEDED_KIND: &str = "linking modifier `as-needed` is only compatible with `dylib`, `framework` and `raw-dylib` linking kinds";
pub const MODIFIER: &str = "invalid linking modifier syntax, expected '+' or '-' prefix before one of: bundle, verbatim, whole-archive, as-needed, export-symbols";
const ORDINAL_FORM: &str = "malformed `link_ordinal` attribute input";
const ORDINAL_KIND: &str = "`#[link_ordinal]` is only supported if link kind is `raw-dylib`";
const ORDINALS: &str = "multiple `link_ordinal` attributes";
pub const ORDINAL_NAME: &str = "cannot use `#[link_name]` with `#[link_ordinal]`";
const SUFFIXED: &str = "suffixed literals are not allowed in attributes";
const OVERRIDE: &str = "overriding linking modifiers from command line is not supported";

/// What a `#[link]` attribute states.
#[derive(Debug, PartialEq, Eq)]
pub enum Stated {
    Library(Named),
    /// The module of a WebAssembly host that has the block's functions.
    Module(String),
}

/// A native library as it is named.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Named {
    pub library: NativeLibrary,
    /// Whether modifiers say how it is linked.
    pub modified: bool,
}

/// Which libraries take a modifier.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Unstated,
    Static,
    Dylib,
    /// A library of Windows that no file describes.
    Raw,
    Framework,
    /// An argument for the linker.
    Argument,
}

/// Reads `attr` of unit `file`, a `#[link(..)]` attribute, and says what is
/// wrong with it. `None` is the form `#[link = "dl"]`, which names nothing.
pub fn read(linter: &Linter<'_>, file: u32, attr: &Attr) -> LResult<Option<Stated>> {
    let source = &linter.k.files[file as usize];
    let (forest, src) = (source.ast.attr_forest(), &source.text);
    let AttrKind::Normal(item) = attr.kind else {
        return Ok(None);
    };
    let error = |at: u32, message: &'static str| LintError::new(file, at, message);
    let form = || error(forest.offset(item.path.lo), FORM);
    let string = |(first, end): (u32, u32)| {
        (linter.expanded.state).attr_string(&source.ast, src, file, (first, end))
    };
    let group = match item.input {
        AttrInput::Group(group) if forest.node(group).group() == Some(Delim::Paren) => group,
        AttrInput::Value { first, after } if string((first, after)).as_deref() == Some("dl") => {
            return Ok(None);
        }
        _ => return Err(form()),
    };
    let mut arguments = Arguments::default();
    for element in elements(forest, group) {
        if element.start >= element.end {
            return Err(form());
        }
        let key = ident_name(src, forest.node(element.start)).map(|(key, _)| key);
        let at = forest.offset(element.start);
        if key == Some("cfg") {
            // Configuration has checked its form.
            if !linter.requests(file, "link_cfg") {
                return Err(error(attr.span.lo, LINK_CFG_GATE));
            }
            arguments.other = true;
            continue;
        }
        let slot = match key {
            Some("name") => &mut arguments.name,
            Some("kind") => &mut arguments.kind,
            Some("modifiers") => &mut arguments.modifiers,
            Some("wasm_import_module") => &mut arguments.module,
            Some("import_name_type") => return Err(error(at, IMPORT_NAME)),
            _ => return Err(form()),
        };
        let value = element.start + 2;
        let written = value < element.end && forest.node(element.start + 1).is_punct(Punct::Eq);
        let text = written.then(|| string((value, element.end))).flatten();
        let (None, Some(text)) = (&slot, text) else {
            return Err(form());
        };
        let place = forest.offset(value);
        if key == Some("name") {
            if text.contains('\0') {
                return Err(error(place, NUL));
            }
            if text.is_empty() {
                return Err(error(place, EMPTY));
            }
        }
        *slot = Some(Argument { at, place, text });
    }
    let kind = match &arguments.kind {
        None => Kind::Unstated,
        Some(kind) => match kind.text.as_str() {
            "static" => Kind::Static,
            "dylib" => Kind::Dylib,
            "framework" if linter.expanded.state.config.platform.is_macos() => Kind::Framework,
            "framework" => return Err(error(kind.place, FRAMEWORK)),
            "raw-dylib" if linter.expanded.state.config.platform.is_windows() => Kind::Raw,
            "raw-dylib" => return Err(error(kind.place, RAW_DYLIB)),
            "link-arg" if linter.requests(file, "link_arg_attribute") => Kind::Argument,
            "link-arg" => return Err(error(kind.place, LINK_ARG)),
            _ => return Err(form()),
        },
    };
    let mut library = NativeLibrary {
        is_static: kind == Kind::Static,
        is_framework: kind == Kind::Framework,
        is_raw: kind == Kind::Raw,
        is_argument: kind == Kind::Argument,
        ..NativeLibrary::default()
    };
    if let Some(modifiers) = &arguments.modifiers {
        let unstable = !linter.requests(file, "native_link_modifiers_as_needed");
        let shared = matches!(kind, Kind::Dylib | Kind::Framework | Kind::Raw);
        let mut seen = Vec::new();
        for modifier in modifiers.text.split(',') {
            let on = modifier.starts_with('+');
            let Some(word) = modifier.strip_prefix(['+', '-']) else {
                return Err(error(modifiers.place, MODIFIER));
            };
            if word == "as-needed" && shared && unstable {
                return Err(error(modifiers.place, AS_NEEDED));
            }
            modify(&mut library, shared, word, on).map_err(|wrong| match wrong {
                Wrong::Unknown => form(),
                Wrong::Kind(message) => LintError::new(file, modifiers.place, message),
            })?;
            if seen.contains(&word) {
                let message =
                    format!("multiple `{word}` modifiers in a single `modifiers` argument");
                return Err(LintError::new(file, modifiers.place, message));
            }
            seen.push(word);
        }
    }
    if let Some(module) = arguments.module {
        let others = [&arguments.name, &arguments.kind, &arguments.modifiers];
        if arguments.other || others.iter().any(|other| other.is_some()) {
            return Err(error(module.at, IMPORT_MODULE));
        }
        return Ok(Some(Stated::Module(module.text)));
    }
    let Some(name) = arguments.name else {
        return Err(error(attr.span.lo, NAMELESS));
    };
    library.name = name.text;
    Ok(Some(Stated::Library(Named {
        library,
        modified: arguments.modifiers.is_some(),
    })))
}

/// The arguments of a `#[link(..)]` attribute, each written once.
#[derive(Default)]
struct Arguments {
    name: Option<Argument>,
    kind: Option<Argument>,
    modifiers: Option<Argument>,
    module: Option<Argument>,
    /// Whether it has another one.
    other: bool,
}

/// `key = "text"`, with the offsets of its key and of its value.
struct Argument {
    at: u32,
    place: u32,
    text: String,
}

/// What is wrong with a modifier.
pub enum Wrong {
    Unknown,
    /// It is for libraries of another kind.
    Kind(String),
}

/// Sets what modifier `word` is about in `library`, whose kind is `static`,
/// `dylib` or not stated.
pub fn modify(library: &mut NativeLibrary, dylib: bool, word: &str, on: bool) -> Result<(), Wrong> {
    match word {
        "verbatim" => library.verbatim = on,
        "bundle" if library.is_static => library.unbundled = !on,
        "whole-archive" if library.is_static => library.whole_archive = on,
        "export-symbols" if library.is_static => library.export_symbols = on,
        "as-needed" if dylib => library.as_needed = on,
        "bundle" | "whole-archive" | "export-symbols" => {
            return Err(Wrong::Kind(format!(
                "linking modifier `{word}` is only compatible with `static` linking kind"
            )));
        }
        "as-needed" => return Err(Wrong::Kind(AS_NEEDED_KIND.into())),
        _ => return Err(Wrong::Unknown),
    }
    Ok(())
}

/// Rejects a `#[link(..)]` among `attrs` of unit `file` that is malformed,
/// or that no stable crate may write.
pub fn check(
    linter: &Linter<'_>,
    file: u32,
    attrs: &[crate::configuration::AttrEffect],
) -> LResult<()> {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    for effect in attrs {
        if crate::configuration::is_link(forest, &source.text, &effect.attr) {
            read(linter, file, &effect.attr)?;
        }
    }
    Ok(())
}

/// Whether the external block `node` of unit `file` declares functions of the
/// Rust ABI. No foreign library has those: the block's `#[link]` attributes
/// are checked, and mean nothing.
pub fn is_rust_abi(linter: &Linter<'_>, file: u32, node: u32) -> bool {
    let source = &linter.k.files[file as usize];
    let ast = &source.ast;
    let syntax::Kind::Item(item) = ast.node(NodeId::from_index(node)).kind else {
        return false;
    };
    let ItemKind::ExternBlock { abi: Some(abi), .. } = ast.item(item).kind else {
        return false;
    };
    matches!(ast.node(abi).kind, syntax::Kind::Literal(name)
        if ast.literal_value(&source.text, name) == Literal::Str("Rust"))
}

/// The argument `input` of a `link_ordinal`: one number of 16 bits without a
/// type.
pub(super) fn ordinal_form(
    forest: &Forest,
    src: &str,
    input: AttrInput,
) -> Result<u16, Cow<'static, str>> {
    let form = Err(ORDINAL_FORM.into());
    let AttrInput::Group(group) = input else {
        return form;
    };
    let mut arguments = elements(forest, group);
    let (Some(argument), None) = (arguments.next(), arguments.next()) else {
        return form;
    };
    let node = forest.node(argument.start);
    let NodeKind::Token(kind @ TokenKind::Integer) = node.kind else {
        return form;
    };
    if argument.end != argument.start + 1 {
        return form;
    }
    let span = node.span;
    let mut scratch = Vec::new();
    match crate::literal::decode(src, Token { kind, span }, &mut scratch) {
        Ok(Some(Literal::Int(number))) if number.ty.is_some() => Err(SUFFIXED.into()),
        Ok(Some(Literal::Int(number))) => u16::try_from(number.magnitude).map_err(|_| {
            let ordinal = number.magnitude;
            format!("ordinal value in `link_ordinal` is too large: `{ordinal}`").into()
        }),
        _ => form,
    }
}

/// Records the `#[link_ordinal(N)]` at `at` of declaration `def`: the number
/// of a symbol in a Windows library that lists it without a name. Another
/// attribute was on the item before if one is `written`.
pub fn ordinal(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    def: u32,
    input: AttrInput,
    written: &mut Option<u32>,
) -> LResult<()> {
    let error = |message| Err(LintError::new(file, at, message));
    let Some(&block) = linter.k.foreign.get(&def) else {
        return Ok(());
    };
    let source = &linter.k.files[file as usize];
    let (forest, src) = (source.ast.attr_forest(), &source.text);
    let ordinal =
        ordinal_form(forest, src, input).map_err(|message| LintError::new(file, at, message))?;
    if written.replace(at).is_some() {
        return error(ORDINALS);
    }
    if !is_rust_abi(linter, file, block) {
        for effect in linter.wrapper_attrs(file, block)?.iter() {
            if crate::configuration::is_link(forest, src, &effect.attr) {
                match read(linter, file, &effect.attr)? {
                    Some(Stated::Library(named)) if named.library.is_raw => {}
                    _ => return error(ORDINAL_KIND),
                }
            }
        }
    }
    linter.linkage.ordinals.insert(def, ordinal);
    Ok(())
}

/// The libraries that the crate's external blocks name, in their order, but
/// for those that a `cfg(..)` leaves out. A linker may need one again after
/// another that calls it; one that the crate's archive has comes once, as
/// does one that is no file, with all its blocks' declarations.
pub fn named(linter: &Linter<'_>) -> LResult<Vec<Named>> {
    let k = linter.k;
    let mut found: Vec<Named> = Vec::new();
    let mut seen: FxMap<Named, ()> = FxMap::default();
    let mut raw: FxMap<Named, usize> = FxMap::default();
    let mut raw_blocks: FxMap<(u32, u32), Vec<usize>> = FxMap::default();
    for &(file, node, _) in &k.extern_blocks {
        if is_rust_abi(linter, file, node) {
            continue;
        }
        let source = &k.files[file as usize];
        for effect in linter.wrapper_attrs(file, node)?.iter() {
            let attr = &effect.attr;
            if !crate::configuration::is_link(source.ast.attr_forest(), &source.text, attr) {
                continue;
            }
            if let Some(Stated::Library(mut library)) = read(linter, file, attr)?
                && let Some(when) = super::linkage::linked_when(linter, file, attr)
            {
                library.library.when = when;
                let one = &library.library;
                if one.is_raw {
                    let at = *raw.entry(library).or_insert_with_key(|library| {
                        found.push(library.clone());
                        found.len() - 1
                    });
                    raw_blocks.entry((file, node)).or_default().push(at);
                    continue;
                }
                let bundled = one.is_static && !one.unbundled;
                if !bundled || seen.insert(library.clone(), ()).is_none() {
                    found.push(library);
                }
            }
        }
    }
    if !raw_blocks.is_empty() {
        let mut declared: Vec<_> = k
            .foreign
            .iter()
            .map(|(&def, &block)| (def, block))
            .collect();
        declared.sort_unstable();
        for (def, block) in declared {
            let d = &k.defs[def as usize];
            let import = Import {
                name: linter.linkage.symbol(k, def).to_owned(),
                ordinal: linter.linkage.ordinals.get(&def).copied(),
                is_function: d.kind == DefKind::Function,
            };
            for &at in raw_blocks.get(&(d.file, block)).into_iter().flatten() {
                let imports = &mut found[at].library.imports;
                imports.push(import.clone());
            }
        }
    }
    Ok(found)
}

/// The libraries `named` as the command line's `passed` ones change them. One
/// that both name is of the kind that the command line says and comes at its
/// place there; the others follow.
pub fn joined(mut named: Vec<Named>, passed: &[Passed]) -> Result<Vec<NativeLibrary>, String> {
    let mut renames = Vec::new();
    for library in passed {
        let name = &library.named.library.name;
        let Some(new) = &library.renamed else {
            continue;
        };
        if new.is_empty() {
            return Err(format!(
                "an empty renaming target was specified for library `{name}`"
            ));
        }
        if !named.iter().any(|known| known.library.name == *name) {
            return Err(format!(
                "renaming of the library `{name}` was specified, however this crate contains no `#[link(...)]` attributes referencing this library"
            ));
        }
        if renames.contains(&name) {
            return Err(format!(
                "multiple renamings were specified for library `{name}`"
            ));
        }
        renames.push(name);
    }
    for given in passed {
        let one = &given.named.library;
        let (mut known, others): (Vec<_>, Vec<_>) =
            (named.into_iter()).partition(|known| known.library.name == one.name);
        named = others;
        if known.is_empty() {
            known.push(given.named.clone());
        } else {
            for known in &mut known {
                if known.modified || given.named.modified {
                    return Err(OVERRIDE.into());
                }
                if given.has_kind {
                    known.library.is_static = one.is_static;
                    known.library.is_raw = false;
                }
                known.library.name = given.renamed.as_ref().unwrap_or(&one.name).clone();
            }
        }
        named.append(&mut known);
    }
    Ok(named.into_iter().map(|named| named.library).collect())
}

#[cfg(test)]
mod tests {
    use super::{Named, NativeLibrary, Passed, joined};

    fn library(name: &str, is_static: bool) -> NativeLibrary {
        NativeLibrary {
            name: name.into(),
            is_static,
            ..NativeLibrary::default()
        }
    }

    fn named(name: &str, is_static: bool) -> Named {
        Named {
            library: library(name, is_static),
            modified: false,
        }
    }

    fn passed(name: &str, kind: Option<bool>, renamed: Option<&str>) -> Passed {
        Passed {
            named: named(name, kind.unwrap_or_default()),
            has_kind: kind.is_some(),
            renamed: renamed.map(str::to_owned),
        }
    }

    #[test]
    fn the_command_line_changes_what_the_source_names() {
        let own = || vec![named("a", false), named("b", true), named("a", true)];
        assert_eq!(
            joined(
                own(),
                &[passed("c", Some(true), None), passed("b", None, None)]
            ),
            Ok(vec![
                library("a", false),
                library("a", true),
                library("c", true),
                library("b", true)
            ])
        );
        assert_eq!(
            joined(own(), &[passed("a", Some(false), Some("d"))]),
            Ok(vec![
                library("b", true),
                library("d", false),
                library("d", false)
            ])
        );
        let twice = [passed("c", None, None), passed("c", Some(true), None)];
        assert_eq!(joined(Vec::new(), &twice), Ok(vec![library("c", true)]));
        for wrong in [
            &[passed("c", None, Some("d"))][..],
            &[passed("a", None, Some(""))],
            &[passed("a", None, Some("d")), passed("a", None, Some("e"))],
        ] {
            assert!(joined(own(), wrong).is_err(), "{wrong:?}");
        }
        let mut modified = passed("a", Some(true), None);
        modified.named.modified = true;
        assert!(joined(own(), &[modified.clone()]).is_err());
        assert!(joined(Vec::new(), &[modified]).is_ok());
    }
}
