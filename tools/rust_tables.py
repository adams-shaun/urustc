#!/usr/bin/env python3
"""Write the tables of the Rust frontend that follow the pinned Rust release, from rustc's sources.

`python3 tools/rust_tables.py EARLIER CURRENT` reads two checkouts of rust-lang/rust, at the tags 1.98.0 and of the
pinned release. The small libraries in the lessons' cases are written for the first, so a table has the names of both.
Where they disagree, the current release counts. `--check` compares the tables and changes nothing. Each table stands
between two comments in its file.
"""
import argparse
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
FRONTEND = ROOT / 'crates/frontend-rust/src'
PRIMITIVES = set('u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize bool char str f16 f32 f64 f128'.split())
TOKEN = re.compile(r"->|::|'\w+|\"[^\"]*\"|\w+|\S")
OPEN, CLOSE = '([{<', ')]}>'
FORMATTER = ['rustfmt', '--edition', '2024', '--config-path', str(ROOT / 'rustfmt.toml'), '--emit', 'stdout']


class Signature:
    """The declaration of an intrinsic, whose types become trees in prefix form."""

    def __init__(self, text):
        self.tokens = TOKEN.findall(re.sub(r'#\[[^\]]*\]', '', text))
        self.at = self.tokens.index('fn')
        self.unsafe = 'unsafe' in self.tokens[:self.at]
        self.name = self.tokens[self.at + 1]
        self.at += 2
        self.kinds, self.generics = '', {}
        if self.peek() == '<':
            for part in self.parts(self.group()):
                if not part[0].startswith("'"):
                    constant = part[0] == 'const'
                    self.generics[part[constant]] = len(self.kinds)
                    self.kinds += 'C' if constant else 'T'
        parameters = self.parts(self.group())
        self.parameters = ' , '.join(' '.join(self.type(each[each.index(':') + 1:]) if each[0] != '...' else ['?'])
                                     for each in parameters)
        result = self.tokens[self.at + 1:] if self.peek() == '->' else ['(', ')']
        self.result = ' '.join(self.type(result[:result.index('where')] if 'where' in result else result))

    def peek(self):
        return self.tokens[self.at] if self.at < len(self.tokens) else None

    def group(self):
        """The tokens inside the brackets that start here."""
        end = self.end(self.tokens, self.at)
        inside, self.at = self.tokens[self.at + 1:end - 1], end
        return inside

    @staticmethod
    def end(tokens, at):
        """The place after the group that starts at `at`."""
        depth = 0
        for place in range(at, len(tokens)):
            depth += (tokens[place] in OPEN) - (tokens[place] in CLOSE)
            if not depth:
                return place + 1
        raise ValueError(f'unbalanced: {tokens}')

    @staticmethod
    def parts(tokens, separator=','):
        found, depth = [[]], 0
        for token in tokens:
            depth += (token in OPEN) - (token in CLOSE)
            if token == separator and not depth:
                found.append([])
            else:
                found[-1].append(token)
        return [part for part in found if part]

    def type(self, tokens):
        first, rest = tokens[0], tokens[1:]
        if first == '&':
            rest = rest[1:] if rest[0].startswith("'") else rest
            return ['&mut', *self.type(rest[1:])] if rest[0] == 'mut' else ['&', *self.type(rest)]
        if first == '*':
            return ['*' + rest[0], *self.type(rest[1:])]
        if first == '(' and self.end(tokens, 0) == len(tokens):
            inside = tokens[1:-1]
            items = self.parts(inside)
            if len(items) == 1 and inside[-1] != ',':
                return self.type(items[0])
            return [f'({len(items)}', *(token for item in items for token in self.type(item))]
        if first == '[':
            parts = self.parts(tokens[1:-1], ';')
            return ['[;]' if len(parts) == 2 else '[]', *self.type(parts[0])]
        if first == '!':
            return ['!']
        if len(tokens) == 1 and first in self.generics:
            return [f'#{self.generics[first]}']
        return [first] if len(tokens) == 1 and first in PRIMITIVES else ['?']


def declaration(text):
    """The start of `text` up to the body or the semicolon."""
    depth = 0
    for match in re.finditer(r'->|[()\[\]<>;{]', text[text.index('fn '):]):
        token = match[0]
        if token in ';{' and not depth:
            return text[:text.index('fn ') + match.start()]
        depth += (token in '([<') - (token in ')]>')
    raise ValueError('a declaration without an end')


def intrinsics(sources):
    """The row of each intrinsic function by name."""
    folder, rows = sources / 'library/core/src/intrinsics', {}
    paths = [folder / 'mod.rs', folder / 'reflection.rs', folder / 'gpu.rs', *sorted(folder.glob('simd/*.rs')),
             sources / 'library/alloc/src/intrinsics.rs']
    for path in filter(Path.is_file, paths):
        text = re.sub(r'^\s*//.*', '', path.read_text(), flags=re.M)
        for match in re.finditer(r'#\[rustc_intrinsic\]', text):
            row = Signature(declaration(text[match.end():]))
            made = (f'Pinned {{ name: "{row.name}", kinds: "{row.kinds}", is_unsafe: {str(row.unsafe).lower()}, '
                    f'params: "{row.parameters}", result: "{row.result}" }},')
            if rows.setdefault(row.name, made) != made:
                raise ValueError(f'two different intrinsics are named {row.name}')
    return rows


def table(path, pattern, start=None):
    """The matches of `pattern` in a source file, or in its part from `start` to the end of that item."""
    text = re.sub(r'^\s*//.*', '', path.read_text(), flags=re.M)
    if start:
        text = re.split(r'\n[}\]]', text[text.index(start):], maxsplit=1)[0]
    found = re.findall(pattern, text)
    if not found:
        raise ValueError(f'nothing found in {path}')
    return found


def quoted(names):
    return {name: f'"{name}",' for name in names}


def language_items(sources):
    kinds = {'Method(MethodKind::Trait{body:false})': 'TraitMethod', 'Method(MethodKind::Inherent)': 'InherentMethod',
             'ForeignFn': 'Fn'}
    rows, folder = {}, sources / 'compiler'
    path = next(path for path in folder.glob('*/src/lang_items.rs') if 'language_item_table! {' in path.read_text())
    for space, name, target, generics in table(path, r'(sym|kw)::(\w+),\s*\w+,\s*Target::([^;]*?),\s*'
                                                     r'GenericRequirement::([\w()]+);'):
        # A keyword's symbol is named like `kw::OffsetOf`.
        name = re.sub(r'(?<!^)(?=[A-Z])', '_', name).lower() if space == 'kw' else name
        target = re.sub(r'\s', '', target)
        target = kinds.get(target, re.sub(r'^(Assoc\w+)\(.*', r'\1', target))
        if not name.startswith('default_trait'):
            rows[name] = f'("{name}", T::{target}, G::{"Any" if generics == "None" else generics}),'
    return rows


def attributes(sources):
    return quoted(table(sources / 'compiler/rustc_feature/src/builtin_attrs.rs', r'sym::(\w+)',
                        'pub static BUILTIN_ATTRIBUTES'))


def macros(sources):
    return quoted([*table(sources / 'compiler/rustc_builtin_macros/src/lib.rs', r'\n\s+(\w+): ',
                          'pub fn register_builtin_macros'), 'quote', 'contracts_ensures', 'contracts_requires'])


def features(sources):
    folder = sources / 'compiler/rustc_feature/src'
    return quoted(table(folder / 'unstable.rs', r'\n\s*\((?:unstable|internal|incomplete), (\w+),')
                  + table(folder / 'accepted.rs', r'\n\s*\(accepted, (\w+),'))


def lints(sources):
    """What the name of each lint and group stands for in a lint attribute."""
    rows, builtin = {}, sources / 'compiler/rustc_lint_defs/src/builtin.rs'
    library = sources / 'compiler/rustc_lint/src'
    entry = r'\n\s+([A-Z][A-Z0-9_]+),'
    # A lint declared there counts if a pass lists it.
    listed = {*table(builtin, entry, 'pub fn lint_vec'), *table(library / 'builtin.rs', entry)}
    for path in [builtin, *sorted(library.rglob('*.rs'))]:
        text = re.sub(r'^\s*//.*', '', path.read_text(), flags=re.M)
        for name, rest in re.findall(r'\n\s+(?:pub(?:\([a-z]+\))? )?([A-Z][A-Z0-9_]+),\s*(?:Allow|Warn|Deny|Forbid),'
                                     r'(.*?)\n\s*}', text, re.S):
            gate = re.search(r'@feature_gate = (\w+)', rest)
            if path != builtin or name in listed:
                rows[name.lower()] = (f'Gated("{gate[1]}")' if gate else
                                      'OfCrate' if re.search(r'\bcrate_level_only', rest) else 'Known')
    library /= 'lib.rs'
    groups = [*table(library, r'add_lint_group!\(\s*"(\w+)"'),
              *table(library, r'register_group_alias\("\w+", "(\w+)"\)'),
              *table(library, r'\n\s+"(\w+)",', 'const RUSTDOC_LINTS'), 'warnings', 'future_incompatible',
              *(f'rust_{edition}_compatibility' for edition in (2018, 2021, 2024))]
    rows |= {name: 'Known' for name in groups}
    rows |= {old: f'Renamed("{new}")' for old, new in table(library, r'register_renamed\("(\w+)", "(\w+)"\)')}
    rows |= {name: 'Removed' for name in table(library, r'register_removed\(\s*"(\w+)"')}
    return {name: f'("{name}", {row}),' for name, row in rows.items()}


# Of each table: its file, its rows, its name and the type of a row.
TABLES = [
    ('sysroot/intrinsic_table.rs', intrinsics, 'pub(super) static PINNED', 'Pinned'),
    ('sysroot/roles.rs', language_items, 'pub const LANG_ITEMS', '(&str, Target, Generics)'),
    ('sysroot/language_features.rs', features, 'const LANGUAGE_FEATURES', '&str'),
    ('expand/attrs.rs', attributes, 'const BUILTIN_ATTRS', '&str'),
    ('expand/declared.rs', macros, 'const REGISTERED', '&str'),
    ('lints/names.rs', lints, 'const NAMES', '(&str, Name)'),
]
MARKED = re.compile(r'(// rust_tables: start\n).*?(// rust_tables: end\n)', re.S)


def formatted(text):
    return subprocess.run(FORMATTER, input=text, capture_output=True, text=True, check=True).stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('earlier', type=Path, help='a checkout of rust-lang/rust at the tag 1.98.0')
    parser.add_argument('current', type=Path, help='a checkout at the tag of the pinned release')
    parser.add_argument('--check', action='store_true', help='report tables that differ and change nothing')
    args = parser.parse_args()
    different = False
    for name, rows, declared, row in TABLES:
        path = FRONTEND / name
        # The binary searches need the names in the order of their bytes.
        found = {**rows(args.earlier), **rows(args.current)}
        # An intrinsic may be declared in either way.
        both = [(key, text) for key, text in rows(args.earlier).items() if found[key] != text and rows is intrinsics]
        found = sorted([*found.items(), *both])
        made = f'{declared}: [{row}; {len(found)}] = [{"".join(text for _, text in found)}];\n'
        before = path.read_text()
        after, count = MARKED.subn(lambda match: match[1] + made + match[2], before)
        if count != 1:
            raise ValueError(f'{name} has {count} places for a table')
        if (after := formatted(after)) != before:
            different = True
            print(f'{path.relative_to(ROOT)} {"differs" if args.check else "written"}')
            if not args.check:
                path.write_text(after)
    return bool(args.check and different)


if __name__ == '__main__':
    sys.exit(main())
