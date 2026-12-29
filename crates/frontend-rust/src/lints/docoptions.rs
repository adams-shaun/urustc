//! The options of a `doc` attribute, for a rustc command line: rustc reads
//! them although only rustdoc uses them. An option it does not know, or not
//! in that form, is `invalid_doc_attributes`, a warning; a wrong alias and
//! two answers to `inline` are errors.

use std::ops::Range;

use super::targets::{CRATE, NO_ALIAS, On, PARAM, Reader, doc_rule, of, owned};
use super::{LResult, Lint};
use crate::attr::{AttrInput, AttrItem};
use crate::lexer::{Punct, TokenKind};
use crate::syntax::{ItemKind, Kind};
use crate::tree::{Forest, NodeKind};

const ALIAS_FORM: &str = "doc alias attribute expects a string `#[doc(alias = \"a\")]` or a list of strings `#[doc(alias(\"a\", \"b\"))]`";
const ALIAS_EMPTY: &str = "`#[doc(alias = \"...\")]` attribute cannot have empty value";
const ALIAS_ENDS: &str = "`#[doc(alias = \"...\")]` cannot start or end with ' '";
const MALFORMED: &str = "malformed `doc` attribute input";
const LITERAL: &str = "attribute value must be a literal";
const WANTS_VALUE: &str = "expected this to be of the form `... = \"...\"`";
const WANTS_NOTHING: &str = "didn't expect any arguments here";
const INTERNAL: &str = "this subset of the `doc` attribute is meant for internal use only";
const HIDE_OR_SHOW: &str = "only `hide` or `show` are allowed in `#[doc(auto_cfg(...))]`";
const TRAIT_FORM: &str =
    "expected either `doc(notable_trait)` or `doc(notable_trait(color=\"...\"))`";

/// What follows an option's name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Given {
    Nothing,
    List(u32),
    /// The value's nodes.
    Value(u32, u32),
}

/// An option as it is written.
struct Written<'a> {
    name: &'a str,
    given: Given,
    /// Where the name is, and what follows it.
    at: u32,
    given_at: u32,
}

/// The elements of list `group`.
fn elements(forest: &Forest, group: u32) -> Vec<Range<u32>> {
    super::elements(forest, group)
        .map(|element| element.start..element.end)
        .collect()
}

/// What the attributes of one owner have said so far.
#[derive(Default)]
pub(super) struct Said {
    aliases: Vec<String>,
    inline: Option<bool>,
    no_crate_inject: bool,
}

impl<'a> Reader<'_, 'a> {
    /// Reads `doc` attribute `item`, whose arguments start at `at`.
    pub(super) fn doc(&mut self, at: u32, item: &AttrItem) -> LResult<()> {
        let forest = self.ast.attr_forest();
        if self.is(PARAM)
            && !matches!(item.input, AttrInput::Value { first, after }
                if self.is_text(first, after))
        {
            return self.error(at, "`#[doc(...)]` isn't allowed on parameters");
        }
        match item.input {
            AttrInput::Group(group) if !forest.children(group).is_empty() => {
                for element in elements(forest, group) {
                    let lo = forest.node(element.start).span.lo;
                    match self.written(element)? {
                        Some(option) => self.doc_option(&option)?,
                        None => self.invalid(lo, WANTS_VALUE),
                    }
                }
            }
            AttrInput::Value { first, after } => {
                if !self.is_text(first, after) {
                    self.invalid(forest.node(first).span.lo, MALFORMED);
                }
            }
            _ => self.invalid(at, "`#[doc]` needs a comment or options"),
        }
        Ok(())
    }

    fn invalid(&mut self, at: u32, message: impl Into<std::borrow::Cow<'static, str>>) {
        self.lint(Lint::InvalidDocAttributes, at, message);
    }

    fn is_text(&self, first: u32, after: u32) -> bool {
        let state = &self.linter.expanded.state;
        state.is_text((self.ast, self.src), self.file, (first, after))
    }

    pub(super) fn string(&self, first: u32, after: u32) -> Option<String> {
        let state = &self.linter.expanded.state;
        state.attr_string(self.ast, self.src, self.file, (first, after))
    }

    /// The option at `nodes`; `None` for a literal.
    fn written(&self, nodes: Range<u32>) -> LResult<Option<Written<'a>>> {
        let forest = self.ast.attr_forest();
        let first = forest.node(nodes.start);
        if first.kind != NodeKind::Token(TokenKind::Ident)
            || matches!(&self.src[first.span.range()], "true" | "false")
        {
            return Ok(None);
        }
        let mut next = nodes.start + 1;
        while forest.is_punct_in(next, &nodes, Punct::PathSep) && next + 1 < nodes.end {
            next += 2;
        }
        let name = &self.src[first.span.lo as usize..forest.node(next - 1).span.hi as usize];
        let (given, given_at) = if next >= nodes.end {
            (Given::Nothing, first.span.lo)
        } else if forest.is_punct_in(next, &nodes, Punct::Eq) {
            let value = forest.node(next + 1);
            if next + 1 >= nodes.end || value.kind == NodeKind::Token(TokenKind::Ident) {
                let word = &self.src[value.span.range()];
                if next + 1 >= nodes.end || !matches!(word, "true" | "false") {
                    return self.error(forest.node(next).span.hi, LITERAL);
                }
            }
            (Given::Value(next + 1, nodes.end), forest.node(next).span.lo)
        } else {
            (Given::List(next), forest.node(next).span.lo)
        };
        Ok(Some(Written {
            name,
            given,
            at: first.span.lo,
            given_at,
        }))
    }

    fn doc_option(&mut self, option: &Written<'a>) -> LResult<()> {
        let (name, at) = (option.name, option.at);
        let internal = match name {
            "keyword" | "attribute" | "fake_variadic" | "search_unbox" => true,
            "rust_logo" => self.is(CRATE),
            _ => false,
        };
        if internal && !self.granted(at, "rustdoc_internals") {
            return self.error(at, INTERNAL);
        }
        match name {
            "alias" => return self.alias(option),
            "hidden" | "masked" | "fake_variadic" | "search_unbox" => {
                self.no_arguments(option);
            }
            "inline" | "no_inline" => {
                if !self.no_arguments(option) {
                    return Ok(());
                }
                let inline = name == "inline";
                if self.said.inline.is_some_and(|before| before != inline) {
                    return self.error(at, "conflicting doc inlining attributes");
                }
                self.said.inline = Some(inline);
            }
            "html_no_source" | "rust_logo" => {
                if !self.no_arguments(option) {
                    return Ok(());
                }
            }
            "html_favicon_url"
            | "html_logo_url"
            | "html_playground_url"
            | "html_root_url"
            | "issue_tracker_base_url" => {
                if !self.text_value(option) {
                    return Ok(());
                }
            }
            "keyword" | "attribute" => {
                if self.text_value(option) && !self.is_unnamed_constant() {
                    let message =
                        format!("`#[doc({name} = \"...\")]` should be used on anonymous constants");
                    return self.error(at, message);
                }
            }
            "auto_cfg" => self.auto_cfg(option)?,
            "notable_trait" => self.notable_trait(option)?,
            "test" => return self.test_options(option),
            // Its predicate is documentation's to read.
            "cfg" => {}
            _ => self.invalid(at, format!("unknown `doc` attribute `{name}`")),
        }
        self.placed(name, at);
        Ok(())
    }

    /// Reports option `name` at `at` where it says nothing.
    fn placed(&mut self, name: &str, at: u32) {
        if doc_rule(name).is_none_or(|rule| self.is(rule.allowed)) {
            return;
        }
        let owner = match name {
            "inline" | "no_inline" => "be applied to a `use` item",
            _ => "be applied at the crate level",
        };
        self.invalid(at, format!("`doc({name})` can only {owner}"));
    }

    /// Whether `option` stands alone, as it must.
    fn no_arguments(&mut self, option: &Written<'_>) -> bool {
        if option.given != Given::Nothing {
            self.invalid(option.given_at, WANTS_NOTHING);
        }
        option.given == Given::Nothing
    }

    /// Whether `option` has a string as its value, as it must.
    fn text_value(&mut self, option: &Written<'_>) -> bool {
        let Given::Value(first, after) = option.given else {
            self.invalid(option.given_at, WANTS_VALUE);
            return false;
        };
        let text = self.string(first, after).is_some();
        if !text {
            let at = self.ast.attr_forest().node(first).span.lo;
            self.invalid(at, MALFORMED);
        }
        text
    }

    fn alias(&mut self, option: &Written<'_>) -> LResult<()> {
        let forest = self.ast.attr_forest();
        let values = match option.given {
            Given::Nothing => return self.error(option.at, ALIAS_FORM),
            Given::Value(first, after) => std::iter::once(first..after).collect(),
            Given::List(group) => elements(forest, group),
        };
        for value in values {
            let at = forest.node(value.start).span.lo;
            let Some(alias) = self.string(value.start, value.end) else {
                return self.error(at, MALFORMED);
            };
            if alias.is_empty() {
                return self.error(at, ALIAS_EMPTY);
            }
            let bad = |c: &char| matches!(c, '"' | '\'') || c.is_whitespace() && *c != ' ';
            if let Some(c) = alias.chars().find(bad) {
                let message = format!("{c:?} character isn't allowed in `#[doc(alias = \"...\")]`");
                return self.error(at, message);
            }
            if alias.starts_with(' ') || alias.ends_with(' ') {
                return self.error(at, ALIAS_ENDS);
            }
            if self.is(NO_ALIAS) {
                let nodes = self.plural();
                return self.error(at, format!("`#[doc(alias = ..)]` isn't allowed on {nodes}"));
            }
            if self.owner_name() == Some(alias.as_str()) {
                let message =
                    format!("`#[doc(alias = \"{alias}\")]` is the same as the item's name");
                return self.error(at, message);
            }
            if self.said.aliases.contains(&alias) {
                self.lint(Lint::UnusedAttributes, at, "doc alias is duplicated");
            } else {
                self.said.aliases.push(alias);
            }
        }
        Ok(())
    }

    /// The name that the owner declares.
    fn owner_name(&self) -> Option<&'a str> {
        let ast = self.ast;
        let name = match ast.node(owned(ast, self.owner)).kind {
            Kind::Item(id) => ast.item(id).name.get()?,
            Kind::Variant(id) => ast.variant(id).name,
            Kind::FieldDef(id) => ast.field(id).name.get()?,
            _ => return None,
        };
        let name = &self.src[name.range()];
        Some(name.strip_prefix("r#").unwrap_or(name))
    }

    fn is_unnamed_constant(&self) -> bool {
        let ast = self.ast;
        match ast.node(owned(ast, self.owner)).kind {
            Kind::Item(id) => {
                let item = ast.item(id);
                matches!(item.kind, ItemKind::Const { .. })
                    && (item.name.get()).is_none_or(|name| &self.src[name.range()] == "_")
            }
            _ => false,
        }
    }

    /// The options of `doc(test(..))`.
    fn test_options(&mut self, option: &Written<'_>) -> LResult<()> {
        let Given::List(group) = option.given else {
            self.invalid(
                option.given_at,
                "`#[doc(test(...)]` takes a list of attributes",
            );
            return Ok(());
        };
        let forest = self.ast.attr_forest();
        for element in elements(forest, group) {
            let at = forest.node(element.start).span.lo;
            let Some(test) = self.written(element)? else {
                self.invalid(at, MALFORMED);
                continue;
            };
            match test.name {
                "no_crate_inject" => {
                    if !self.no_arguments(&test) {
                        continue;
                    }
                    if std::mem::replace(&mut self.said.no_crate_inject, true) {
                        self.invalid(at, "unused attribute");
                        continue;
                    }
                    self.placed("no_crate_inject", at);
                }
                "attr" if matches!(test.given, Given::List(_)) => {}
                "attr" => self.invalid(self.attribute_at, MALFORMED),
                name => self.invalid(at, format!("unknown `doc(test)` attribute `{name}`")),
            }
        }
        Ok(())
    }

    /// `doc(notable_trait)` and its color.
    fn notable_trait(&mut self, option: &Written<'_>) -> LResult<()> {
        const COLORS: [&str; 9] = [
            "grey",
            "gray",
            "red",
            "green",
            "yellow",
            "blue",
            "magenta",
            "cyan",
            "transparent",
        ];
        let forest = self.ast.attr_forest();
        match option.given {
            Given::Nothing => {}
            Given::Value(..) => {
                self.invalid(option.at, TRAIT_FORM);
                return Ok(());
            }
            Given::List(group) => {
                let list = elements(forest, group);
                let mut colors = Vec::new();
                for element in list {
                    match self.written(element)? {
                        Some(color) if color.name == "color" => colors.push(color),
                        _ => {
                            self.invalid(option.at, TRAIT_FORM);
                            return Ok(());
                        }
                    }
                }
                if let Some(second) = colors.get(1) {
                    self.invalid(second.at, "only one color can be specified");
                    return Ok(());
                }
                if let Some(color) = colors.first() {
                    let Given::Value(first, after) = color.given else {
                        self.invalid(color.at, TRAIT_FORM);
                        return Ok(());
                    };
                    match self.string(first, after) {
                        None => {
                            self.invalid(option.at, TRAIT_FORM);
                            return Ok(());
                        }
                        Some(name) if !COLORS.contains(&name.as_str()) => {
                            let at = forest.node(first).span.lo;
                            self.invalid(at, "invalid color for a notable trait");
                            return Ok(());
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        if !self.is(of(&[On::Trait])) {
            self.invalid(
                option.at,
                "`#![doc(notable_trait)]` must be a trait attribute",
            );
        }
        Ok(())
    }

    /// `doc(auto_cfg)`, its switch, and its lists of configuration options
    /// to hide or to show.
    fn auto_cfg(&mut self, option: &Written<'_>) -> LResult<()> {
        let forest = self.ast.attr_forest();
        let group = match option.given {
            Given::Nothing => return Ok(()),
            Given::Value(first, _) => {
                let value = forest.node(first).span;
                if !matches!(&self.src[value.range()], "true" | "false") {
                    self.invalid(value.lo, "expected boolean for `#[doc(auto_cfg = ...)]`");
                }
                return Ok(());
            }
            Given::List(group) => group,
        };
        for element in elements(forest, group) {
            let at = forest.node(element.start).span.lo;
            let Some(list) = self.written(element)? else {
                self.invalid(at, HIDE_OR_SHOW);
                continue;
            };
            let name = list.name;
            if !matches!(name, "hide" | "show") {
                self.invalid(at, HIDE_OR_SHOW);
                continue;
            }
            let Given::List(group) = list.given else {
                let message = format!("`#![doc(auto_cfg({name}(...)))]` expects a list of items");
                self.invalid(at, message);
                continue;
            };
            self.auto_cfg_list(name, group)?;
        }
        Ok(())
    }

    /// The options in list `group` of `doc(auto_cfg(name(..)))`: names, then
    /// perhaps `values(..)`.
    fn auto_cfg_list(&mut self, name: &str, group: u32) -> LResult<()> {
        let forest = self.ast.attr_forest();
        let unexpected = format!(
            "unexpected item in `#![doc(auto_cfg({name}(...)))]`: only identifiers and `values()` are allowed"
        );
        let (mut names, mut values) = (false, false);
        for element in elements(forest, group) {
            let at = forest.node(element.start).span.lo;
            let Some(item) = self.written(element)? else {
                self.invalid(at, unexpected);
                return Ok(());
            };
            match item.given {
                Given::Nothing if !values => names = true,
                Given::List(_) if !values && item.name != "values" => {
                    return self.error(at, MALFORMED);
                }
                Given::List(_) if !values && !names => {
                    self.invalid(at, "`values()` needs a configuration option before it");
                    return Ok(());
                }
                Given::List(list) if !values => {
                    values = true;
                    self.auto_cfg_values(list)?;
                }
                Given::Value(..) => self.invalid(at, unexpected.clone()),
                _ => self.invalid(at, "unexpected item after `values()`"),
            }
        }
        Ok(())
    }

    /// The values in list `group`: strings, `any()` alone, and `none()`.
    fn auto_cfg_values(&mut self, group: u32) -> LResult<()> {
        const MIXED: &str = "`any()` was used when other values were provided";
        let forest = self.ast.attr_forest();
        let (mut any, mut listed) = (None, false);
        for element in elements(forest, group) {
            let (first, after) = (element.start, element.end);
            let at = forest.node(first).span.lo;
            let item = match self.written(element)? {
                None if self.string(first, after).is_none() => {
                    self.invalid(at, "unexpected item in `values()`");
                    continue;
                }
                None => {
                    match any {
                        Some(any) => self.invalid(any, MIXED),
                        None => listed = true,
                    }
                    continue;
                }
                Some(item) => item,
            };
            let empty = matches!(item.given, Given::List(list) if forest.children(list).is_empty());
            match item.name {
                "any" if empty && listed => self.invalid(at, MIXED),
                "any" if empty => any = Some(at),
                "none" if empty => listed |= any.is_none(),
                _ => self.invalid(at, "unexpected item in `values()`"),
            }
        }
        Ok(())
    }
}
