//! A library's object for Windows as many: GNU's linker leaves out no code
//! there that the unwind tables name, and they name all of it. But it takes
//! from an archive only the members that a program needs. So each function and
//! static that others use is a member with what it alone uses.
//!
//! The backend gives each a section. What one part has and another needs gets
//! a name that no other library has.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use super::coff::{self, More, Object, Relocation, Section, Symbol};
use urc_frontend_rust::metadata::pack::hash;

/// One of several equal sections, of which a linker takes one.
const ANY: u32 = 0x1000;
/// `IMAGE_REL_AMD64_ADDR64`, the relocation of eight bytes.
const ADDRESS: u16 = 1;
/// What an entry of the list of functions is: where one begins and ends, and
/// what its frame is like.
const ENTRY: u32 = 12;

/// Where a section goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// With what alone needs it, or on its own.
    Own,
    /// To the first part, which every other one needs.
    First,
    /// To each part that needs it: a cell with an address.
    Copied,
    /// Its pieces go with the functions they are of.
    Cut,
}

/// Some bytes of a section that is cut, with the section they go with.
#[derive(Clone, Copy)]
struct Piece {
    section: usize,
    start: u32,
    end: u32,
    owner: usize,
}

/// `object` as a library's members, the first of which has what the backend
/// gave no section of its own. An object that is no such one stays whole.
pub fn split(object: &[u8]) -> Vec<Vec<u8>> {
    let whole = Object::read(object);
    let parts = whole.and_then(|whole| Parts::of(&whole, hash(&[object]))?.write());
    parts.unwrap_or_else(|| vec![object.to_vec()])
}

struct Parts<'w, 'o> {
    whole: &'w Object<'o>,
    /// Begins the names that this object's parts give one another.
    prefix: String,
    fates: Vec<Fate>,
    pieces: Vec<Piece>,
    /// The part of each section, by the least of the part's sections. The
    /// first part's is the number of sections.
    groups: Vec<usize>,
    /// Whether another part needs a section that has no name for others.
    asked: Vec<bool>,
    /// Whether nothing needs a section, nor could.
    dead: Vec<bool>,
}

/// What a symbol is for the parts.
enum Place {
    /// Something of the section, and whether others know the symbol.
    Here(usize, bool),
    Elsewhere,
}

fn place(symbol: &Symbol<'_>) -> Place {
    match usize::try_from(symbol.section) {
        Ok(section @ 1..) => Place::Here(section - 1, symbol.class == coff::EXTERNAL),
        _ => Place::Elsewhere,
    }
}

fn fate(section: &Section<'_>) -> Fate {
    const OWN: [&[u8]; 7] = [
        b".text", b".rdata", b".data", b".bss", b".tls", b".pdata", b".xdata",
    ];
    let any = section.flags & ANY != 0;
    let kind = section.name.split(|&byte| byte == b'$').next();
    if any && section.name.starts_with(b".rdata$.refptr.") {
        Fate::Copied
    } else if !any && matches!(&*section.name, b".pdata" | b".xdata") {
        Fate::Cut
    } else if kind.is_some_and(|kind| OWN.contains(&kind)) {
        Fate::Own
    } else {
        Fate::First
    }
}

/// The root of `at`'s group, and shorter ways to it.
fn root(groups: &mut [usize], mut at: usize) -> usize {
    while groups[at] != at {
        groups[at] = groups[groups[at]];
        at = groups[at];
    }
    at
}

fn unite(groups: &mut [usize], a: usize, b: usize) {
    let (a, b) = (root(groups, a), root(groups, b));
    // The first part's root is the largest number and stays one.
    let first = groups.len() - 1;
    let (from, to) = match a == first || (b != first && a < b) {
        true => (b, a),
        false => (a, b),
    };
    groups[from] = to;
}

impl<'w, 'o> Parts<'w, 'o> {
    fn of(whole: &'w Object<'o>, id: u128) -> Option<Self> {
        let count = whole.sections.len();
        let mut parts = Parts {
            whole,
            prefix: format!("part.{id:032x}."),
            fates: whole.sections.iter().map(fate).collect(),
            pieces: Vec::new(),
            groups: (0..=count).collect(),
            asked: vec![false; count],
            dead: vec![false; count + 1],
        };
        // What stands for a weak symbol, or stays unused, is the first's.
        let mut known = vec![false; count];
        for symbol in &whole.symbols {
            let of = match symbol.more {
                More::Weak(of, coff::ALIAS) => &whole.symbols[of],
                _ => symbol,
            };
            let Place::Here(section, others) = place(of) else {
                continue;
            };
            let weak = symbol.class == coff::WEAK_EXTERNAL;
            if weak || symbol.kind & coff::RETAINED != 0 {
                parts.fates[section] = Fate::First;
            }
            known[section] |= others;
        }
        parts.cut()?;
        parts.unite_fixed();
        parts.unite_private(&known);
        parts.ask();
        Some(parts)
    }

    /// Finds the pieces of the unwind tables. An entry of the list names the
    /// function, and what its frame is like up to the next such place.
    fn cut(&mut self) -> Option<()> {
        let mut others = false;
        self.uses(|_, relocation| {
            let to = place(&self.whole.symbols[relocation.symbol]);
            others |= matches!(to, Place::Here(to, _) if self.fates[to] == Fate::Cut);
        });
        if others {
            return None;
        }
        let mut frames: BTreeMap<(usize, u32), usize> = BTreeMap::new();
        for (at, section) in self.whole.sections.iter().enumerate() {
            if self.fates[at] != Fate::Cut || &*section.name != b".pdata" {
                continue;
            }
            let entries = section.relocations.as_chunks::<3>();
            let whole = entries.1.is_empty() && section.size == ENTRY * entries.0.len() as u32;
            if !whole {
                return None;
            }
            for (number, [start, end, frame]) in entries.0.iter().enumerate() {
                let first = ENTRY * number as u32;
                if [start.at, end.at, frame.at] != [first, first + 4, first + 8] {
                    return None;
                }
                let target = |of: &Relocation| match place(&self.whole.symbols[of.symbol]) {
                    Place::Here(section, _) => Some(section),
                    Place::Elsewhere => None,
                };
                let (owner, table) = (target(start)?, target(frame)?);
                if self.fates[table] != Fate::Cut {
                    return None;
                }
                self.pieces.push(Piece {
                    section: at,
                    start: first,
                    end: first + ENTRY,
                    owner,
                });
                let field = section.bytes.get(frame.at as usize..)?.first_chunk()?;
                let known = *frames
                    .entry((table, u32::from_le_bytes(*field)))
                    .or_insert(owner);
                if known != owner {
                    return None;
                }
            }
        }
        let mut frames = frames.into_iter().peekable();
        while let Some(((section, start), owner)) = frames.next() {
            let end = match frames.peek() {
                Some(&((next, end), _)) if next == section => end,
                _ => self.whole.sections[section].size,
            };
            self.pieces.push(Piece {
                section,
                start,
                end,
                owner,
            });
        }
        Some(())
    }

    /// Calls `each` with the section that needs something, or that a piece
    /// goes with, and what it needs.
    fn uses(&self, mut each: impl FnMut(usize, &Relocation)) {
        for (at, section) in self.whole.sections.iter().enumerate() {
            if matches!(self.fates[at], Fate::Own | Fate::First) {
                (section.relocations.iter()).for_each(|relocation| each(at, relocation));
            }
        }
        for piece in &self.pieces {
            (self.within(piece)).for_each(|relocation| each(piece.owner, relocation));
        }
    }

    /// The name for other parts of the start of a section.
    fn name(&self, section: usize) -> Vec<u8> {
        format!("{}{section}", self.prefix).into_bytes()
    }

    fn within(&self, piece: &Piece) -> impl Iterator<Item = &'w Relocation> + use<'w, 'o> {
        let (start, end) = (piece.start, piece.end);
        let all = &self.whole.sections[piece.section].relocations;
        let first = all.partition_point(|relocation| relocation.at < start);
        (all[first..].iter()).take_while(move |relocation| relocation.at < end)
    }

    /// Unites what no name can part: the sections of the first part, and
    /// those of which a linker takes one with what they are for.
    fn unite_fixed(&mut self) {
        let mut groups = std::mem::take(&mut self.groups);
        let first = groups.len() - 1;
        for (at, &fate) in self.fates.iter().enumerate() {
            if fate == Fate::First {
                unite(&mut groups, at, first);
            }
        }
        self.uses(|from, relocation| {
            if let Place::Here(to, others) = place(&self.whole.symbols[relocation.symbol])
                && self.fates[to] == Fate::Own
            {
                let tables = self.whole.sections[from].name.starts_with(b".pdata$");
                if tables || !others && self.whole.sections[to].flags & ANY != 0 {
                    unite(&mut groups, from, to);
                }
            }
        });
        self.groups = groups;
    }

    /// Unites a part that others do not know with the only one that needs it.
    /// `known` says which sections others know. What nobody needs is left out.
    fn unite_private(&mut self, known: &[bool]) {
        const NOBODY: usize = usize::MAX;
        const SEVERAL: usize = usize::MAX - 1;
        let mut groups = std::mem::take(&mut self.groups);
        let first = groups.len() - 1;
        let users = loop {
            // Of each group, by its root.
            let mut users = vec![NOBODY; groups.len()];
            users[first] = SEVERAL;
            for (at, _) in known.iter().enumerate().filter(|(_, known)| **known) {
                users[root(&mut groups, at)] = SEVERAL;
            }
            self.uses(|from, relocation| {
                if let Place::Here(to, _) = place(&self.whole.symbols[relocation.symbol])
                    && self.fates[to] == Fate::Own
                {
                    let (from, to) = (root(&mut groups, from), root(&mut groups, to));
                    if from != to && users[to] != from {
                        users[to] = if users[to] == NOBODY { from } else { SEVERAL };
                    }
                }
            });
            let mut changed = false;
            for (to, &user) in users.iter().enumerate() {
                if user < SEVERAL {
                    changed = true;
                    unite(&mut groups, user, to);
                }
            }
            if !changed {
                break users;
            }
        };
        for at in 0..groups.len() {
            groups[at] = root(&mut groups, at);
            self.dead[at] = users[groups[at]] == NOBODY;
        }
        self.groups = groups;
    }

    fn ask(&mut self) {
        let mut asked = std::mem::take(&mut self.asked);
        self.uses(|from, relocation| {
            if let Place::Here(to, false) = place(&self.whole.symbols[relocation.symbol])
                && self.fates[to] == Fate::Own
            {
                asked[to] |= self.groups[from] != self.groups[to];
            }
        });
        self.asked = asked;
    }

    fn write(&self) -> Option<Vec<Vec<u8>>> {
        let first = self.fates.len();
        // What is in each part: its sections, and its pieces of others.
        let mut parts: BTreeMap<usize, (Vec<usize>, Vec<Piece>)> = BTreeMap::new();
        for (at, &fate) in self.fates.iter().enumerate() {
            let group = self.groups[at];
            if matches!(fate, Fate::Own | Fate::First) && !self.dead[at] {
                parts.entry(group).or_default().0.push(at);
            }
        }
        let mut pieces = self.pieces.clone();
        pieces.sort_unstable_by_key(|piece| (piece.section, piece.start));
        for piece in pieces {
            if !self.dead[piece.owner] {
                (parts.entry(self.groups[piece.owner]).or_default().1).push(piece);
            }
        }
        // The symbols of each section, whose own is the first, and those that
        // define something without one.
        let mut symbols = vec![Vec::new(); first];
        let mut others = Vec::new();
        for (at, symbol) in self.whole.symbols.iter().enumerate() {
            match place(symbol) {
                Place::Here(section, _) => symbols[section].push(at),
                Place::Elsewhere if defines(symbol) => others.push(at),
                Place::Elsewhere => {}
            }
        }
        let own = |symbols: &Vec<usize>| {
            let own = symbols.first();
            own.is_some_and(|&at| matches!(self.whole.symbols[at].more, More::Section(_)))
        };
        if !symbols.iter().all(own) {
            return None;
        }
        let head = parts.remove(&first).unwrap_or_default();
        let needed = !head.0.is_empty() || !others.is_empty();
        let mut written = vec![Part::new(self, &symbols).write(&head, Some(&others), needed)?];
        for part in parts.values() {
            written.push(Part::new(self, &symbols).write(part, None, needed)?);
        }
        Some(written)
    }
}

/// Whether a symbol without a section is a definition.
fn defines(symbol: &Symbol<'_>) -> bool {
    match symbol.more {
        More::Weak(_, meaning) => meaning == coff::ALIAS,
        // A number, or something that a linker gives as many bytes.
        _ => symbol.class == coff::EXTERNAL && (symbol.section != 0 || symbol.value != 0),
    }
}

/// One part while it is put together.
struct Part<'p, 'o> {
    parts: &'p Parts<'p, 'o>,
    /// The symbols of each section of the whole object.
    listed: &'p [Vec<usize>],
    object: Object<'o>,
    /// The part's sections by those of the whole object.
    sections: HashMap<usize, usize>,
    /// The part's symbols by those of the whole object, and by name those of
    /// other parts and objects.
    symbols: HashMap<usize, usize>,
    names: HashMap<Vec<u8>, usize>,
}

impl<'p, 'o> Part<'p, 'o> {
    fn new(parts: &'p Parts<'p, 'o>, listed: &'p [Vec<usize>]) -> Self {
        Part {
            parts,
            listed,
            object: Object::default(),
            sections: HashMap::new(),
            symbols: HashMap::new(),
            names: HashMap::new(),
        }
    }

    /// The part with the whole sections and pieces of `has`. The first one
    /// has definitions without a section too, and the rest name it if it is
    /// `needed`.
    fn write(
        mut self,
        has: &(Vec<usize>, Vec<Piece>),
        first: Option<&[usize]>,
        needed: bool,
    ) -> Option<Vec<u8>> {
        let whole = self.parts.whole;
        let (own, pieces) = has;
        // Where each section's relocations come from, and how far their places
        // move.
        let mut sources: Vec<(usize, Vec<(Piece, u32)>)> = Vec::new();
        let all = |section: usize| Piece {
            section,
            start: 0,
            end: u32::MAX,
            owner: section,
        };
        for &section in own {
            self.add(section, whole.sections[section].bytes.clone());
            sources.push((section, vec![(all(section), 0)]));
        }
        for &section in own {
            for relocation in &whole.sections[section].relocations {
                if let Place::Here(cell, _) = place(&whole.symbols[relocation.symbol])
                    && self.parts.fates[cell] == Fate::Copied
                    && !self.sections.contains_key(&cell)
                {
                    self.add(cell, whole.sections[cell].bytes.clone());
                    sources.push((cell, vec![(all(cell), 0)]));
                }
            }
        }
        for pieces in pieces.chunk_by(|a, b| a.section == b.section) {
            let section = pieces[0].section;
            let from = &whole.sections[section].bytes;
            let mut bytes = Vec::new();
            let mut moved = Vec::new();
            for &piece in pieces {
                bytes.resize(bytes.len().next_multiple_of(4), 0);
                moved.push((piece, bytes.len() as u32));
                let range = piece.start as usize..piece.end as usize;
                bytes.extend_from_slice(from.get(range)?);
            }
            self.add(section, bytes.into());
            sources.push((section, moved));
        }
        for (section, _) in &sources {
            for &at in &self.listed[*section][1..] {
                self.take(at);
            }
        }
        for &at in first.unwrap_or_default() {
            self.take(at);
        }
        for &section in own {
            if self.parts.asked[section] {
                let name = self.parts.name(section);
                let number = self.sections[&section] as i32 + 1;
                self.name(name, number);
            }
        }
        if needed {
            let name = format!("{}first", self.parts.prefix).into_bytes();
            self.name(name, if first.is_some() { -1 } else { 0 });
        }
        for (section, pieces) in &sources {
            self.relocate(*section, pieces, &sources)?;
        }
        Some(self.object.write())
    }

    /// Adds the section `from`, which has `bytes` here, with its symbol. Its
    /// relocations follow ([`Part::relocate`]): a table that is cut has those
    /// of every function, too many to copy for each.
    fn add(&mut self, from: usize, bytes: Cow<'o, [u8]>) {
        self.sections.insert(from, self.object.sections.len());
        let whole = &self.parts.whole.sections[from];
        self.object.sections.push(Section {
            name: whole.name.clone(),
            flags: whole.flags,
            // One of zeros has no bytes.
            size: if bytes.is_empty() {
                whole.size
            } else {
                bytes.len() as u32
            },
            bytes,
            relocations: Vec::new(),
        });
        self.take(self.listed[from][0]);
    }

    /// Adds a symbol of the whole object with what it stands for.
    fn take(&mut self, at: usize) -> usize {
        if let Some(&known) = self.symbols.get(&at) {
            return known;
        }
        let mut symbol = self.parts.whole.symbols[at].clone();
        if let Place::Here(section, _) = place(&symbol) {
            symbol.section = self.sections[&section] as i32 + 1;
        }
        if let More::Weak(of, _) = &mut symbol.more {
            *of = self.take(*of);
        }
        self.object.symbols.push(symbol);
        let number = self.object.symbols.len() - 1;
        self.symbols.insert(at, number);
        number
    }

    /// The symbol by which parts know something, here the start of the
    /// section with the number, or elsewhere.
    fn name(&mut self, name: Vec<u8>, section: i32) -> usize {
        if let Some(&known) = self.names.get(&name) {
            return known;
        }
        self.object.symbols.push(Symbol {
            name: name.clone().into(),
            value: 0,
            section,
            // GNU's linker compares the types that a symbol has.
            kind: if section == 0 { 0 } else { coff::HIDDEN },
            class: coff::EXTERNAL,
            more: More::Nothing,
        });
        let number = self.object.symbols.len() - 1;
        self.names.insert(name, number);
        number
    }

    /// Adds the relocations of the part's section that is, or is of, the
    /// whole object's `section`.
    fn relocate(
        &mut self,
        section: usize,
        pieces: &[(Piece, u32)],
        sources: &[(usize, Vec<(Piece, u32)>)],
    ) -> Option<()> {
        let whole = self.parts.whole;
        let new = self.sections[&section];
        for &(piece, start) in pieces {
            for relocation in self.parts.within(&piece) {
                let at = relocation.at - piece.start + start;
                let symbol = &whole.symbols[relocation.symbol];
                let width = if relocation.kind == ADDRESS { 8 } else { 4 };
                let field = at as usize..at as usize + width;
                // How much farther the place is from the symbol.
                let mut more = 0;
                let number = match place(symbol) {
                    Place::Here(to, _) if self.sections.contains_key(&to) => {
                        if self.parts.fates[to] == Fate::Cut {
                            let bytes = self.object.sections[new].bytes.get(field.clone())?;
                            let old = u32::from_le_bytes(*bytes.first_chunk()?);
                            let (_, moved) = sources.iter().find(|(section, _)| *section == to)?;
                            let (piece, start) = (moved.iter())
                                .find(|(piece, _)| (piece.start..piece.end).contains(&old))?;
                            more = i64::from(*start) - i64::from(piece.start);
                        }
                        self.take(relocation.symbol)
                    }
                    Place::Here(to, others) => {
                        let name = match others {
                            true => symbol.name.to_vec(),
                            false => {
                                more = i64::from(symbol.value);
                                self.parts.name(to)
                            }
                        };
                        self.name(name, 0)
                    }
                    Place::Elsewhere if defines(symbol) => {
                        match self.symbols.get(&relocation.symbol) {
                            Some(&known) => known,
                            None => self.name(symbol.name.to_vec(), 0),
                        }
                    }
                    Place::Elsewhere => self.take(relocation.symbol),
                };
                let to = &mut self.object.sections[new];
                if more != 0 {
                    let field = to.bytes.to_mut().get_mut(field)?;
                    let mut word = [0; 8];
                    word[..width].copy_from_slice(field);
                    let sum = i64::from_le_bytes(word).wrapping_add(more);
                    field.copy_from_slice(&sum.to_le_bytes()[..width]);
                }
                to.relocations.push(Relocation {
                    at,
                    symbol: number,
                    kind: relocation.kind,
                });
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::coff::{self, More, Object, Relocation, Section, Symbol};
    use super::{ADDRESS, ANY, split};

    const RELATIVE: u16 = 4;
    const IN_IMAGE: u16 = 3;

    /// Adds a section of `size` bytes with its symbol, and gives that.
    fn section(object: &mut Object<'_>, name: &str, flags: u32, size: u32) -> usize {
        object.sections.push(Section {
            name: name.as_bytes().to_vec().into(),
            flags,
            size,
            bytes: vec![0; size as usize].into(),
            relocations: Vec::new(),
        });
        let number = object.sections.len() as i32;
        let rule = if flags & ANY == 0 { 0 } else { 2 };
        symbol(object, name, number, coff::STATIC, More::Section(rule))
    }

    fn symbol(object: &mut Object<'_>, name: &str, section: i32, class: u8, more: More) -> usize {
        object.symbols.push(Symbol {
            name: name.as_bytes().to_vec().into(),
            value: 0,
            section,
            kind: 0,
            class,
            more,
        });
        object.symbols.len() - 1
    }

    fn external(object: &mut Object<'_>, name: &str, of: Option<usize>) -> usize {
        let section = of.map_or(0, |of| object.symbols[of].section);
        symbol(object, name, section, coff::EXTERNAL, More::Nothing)
    }

    fn relocate(object: &mut Object<'_>, from: usize, at: u32, kind: u16, symbol: usize) {
        let from = object.symbols[from].section as usize - 1;
        let relocation = Relocation { at, symbol, kind };
        object.sections[from].relocations.push(relocation);
    }

    /// Adds what the list of functions says of one, whose frame has the next
    /// four bytes of `frames`.
    fn entry(object: &mut Object<'_>, (list, frames): (usize, usize), at: u32, function: usize) {
        for (field, target) in [function, function, frames].into_iter().enumerate() {
            relocate(object, list, 12 * at + 4 * field as u32, IN_IMAGE, target);
        }
        let own = object.symbols[list].section as usize - 1;
        let field = 12 * at as usize + 8;
        object.sections[own].bytes.to_mut()[field] = 4 * at as u8;
        let own = object.symbols[frames].section as usize - 1;
        object.sections[own].bytes.to_mut()[4 * at as usize] = 1 + at as u8;
    }

    fn sections(object: &Object<'_>) -> Vec<String> {
        let names = object.sections.iter();
        names
            .map(|one| String::from_utf8(one.name.to_vec()).unwrap())
            .collect()
    }

    /// The names that others know or are asked for: what the object defines,
    /// and what it needs.
    fn names(object: &Object<'_>) -> [Vec<String>; 2] {
        let mut found = [const { Vec::new() }; 2];
        for symbol in &object.symbols {
            let name = String::from_utf8(symbol.name.to_vec()).unwrap();
            // The library's number is another one for each object.
            let name = match name.split('.').collect::<Vec<_>>()[..] {
                ["part", _, own] => format!("part.{own}"),
                _ => name,
            };
            match (symbol.class, symbol.section) {
                (coff::EXTERNAL, 0) => found[1].push(name),
                (coff::EXTERNAL, _) => found[0].push(name),
                _ => {}
            }
        }
        found
    }

    /// Two functions for others, `one` and `two`. Each needs the function
    /// `shared`, and `one` alone needs `only` and a text.
    fn library() -> Object<'static> {
        let mut object = Object::default();
        let texts = ["one", "two", "shared", "only"].map(|name| {
            let own = section(&mut object, ".text", 0, 16);
            let class = if name.len() == 3 {
                coff::EXTERNAL
            } else {
                coff::STATIC
            };
            let number = object.symbols[own].section;
            symbol(&mut object, name, number, class, More::Nothing);
            own
        });
        let [one, two, shared, only] = texts;
        let text = section(&mut object, ".rdata$", 0, 8);
        let unwind = (
            section(&mut object, ".pdata", 0, 48),
            section(&mut object, ".xdata", 0, 16),
        );
        for (at, function) in texts.into_iter().enumerate() {
            entry(&mut object, unwind, at as u32, function);
        }
        relocate(&mut object, one, 0, RELATIVE, shared);
        relocate(&mut object, one, 4, RELATIVE, only);
        relocate(&mut object, only, 0, RELATIVE, text);
        relocate(&mut object, two, 0, RELATIVE, shared);
        let missing = external(&mut object, "missing", None);
        relocate(&mut object, two, 4, RELATIVE, missing);
        object
    }

    #[test]
    fn an_object_with_more_sections_has_another_header() {
        const CODE: u32 = 0x20;
        for count in [0x7fff, 0x8000, 0x1_0001] {
            let mut object = Object::default();
            for number in 1..=count {
                let flags = if number % 2 == 0 { 0 } else { CODE };
                let own = section(&mut object, ".text", flags, 4);
                external(&mut object, &format!("function{number}"), Some(own));
            }
            let last = object.symbols.len() - 2;
            relocate(&mut object, 0, 0, RELATIVE, last);
            let bytes = object.write();
            assert!(coff::is_object(&bytes));
            assert_eq!(bytes.starts_with(coff::LARGE), count > 0x7fff);
            assert_eq!(coff::definitions(&bytes, true).len(), count as usize);
            let data = coff::data(&bytes);
            assert_eq!(data.len(), count as usize / 2);
            assert_eq!(
                data[data.len() - 1],
                format!("function{}", count & !1).as_bytes()
            );
            let read = Object::read(&bytes).expect("an object");
            assert_eq!(names(&read), names(&object));
            assert_eq!(read.symbols[last].section, count);
            assert_eq!(read.sections[0].relocations[0].symbol, last);
            assert_eq!(read.write(), bytes);
        }
    }

    #[test]
    fn a_function_goes_with_what_it_alone_needs_and_its_frame() {
        let parts = split(&library().write());
        let parts: Vec<_> = (parts.iter())
            .map(|part| Object::read(part).unwrap())
            .collect();
        assert_eq!(parts.len(), 4);
        assert_eq!(sections(&parts[0]), [""; 0]);
        let own = [".text", ".text", ".rdata$", ".pdata", ".xdata"];
        assert_eq!(sections(&parts[1]), own);
        let some = |name: &str| vec![name.to_owned()];
        assert_eq!(names(&parts[1]), [some("one"), some("part.2")]);
        assert_eq!(sections(&parts[2]), [".text", ".pdata", ".xdata"]);
        let needs = vec!["part.2".to_owned(), "missing".to_owned()];
        assert_eq!(names(&parts[2]), [some("two"), needs]);
        assert_eq!(names(&parts[3]), [some("part.2"), Vec::new()]);
        // The frames of `one` and `only`, the first and the last of the
        // object, follow each other, and so do the places of them.
        assert_eq!(*parts[1].sections[4].bytes, [1, 0, 0, 0, 4, 0, 0, 0]);
        let places = [8, 20].map(|at| parts[1].sections[3].bytes[at]);
        assert_eq!(places, [0, 4]);
    }

    #[test]
    fn every_part_needs_what_stays_unused() {
        let mut object = library();
        let kept = section(&mut object, ".CRT$XCU", 0, 8);
        relocate(&mut object, kept, 0, ADDRESS, 0);
        let parts = split(&object.write());
        let parts: Vec<_> = (parts.iter())
            .map(|part| Object::read(part).unwrap())
            .collect();
        assert_eq!(sections(&parts[0]), [".CRT$XCU"]);
        assert_eq!(names(&parts[0]), [["part.first"], ["part.0"]]);
        for part in &parts[1..] {
            assert!(names(part)[1].contains(&"part.first".to_owned()));
        }
    }

    #[test]
    fn one_of_several_sections_is_whole_and_cells_are_in_each_part() {
        let mut object = library();
        let cell = section(&mut object, ".rdata$.refptr.data", ANY, 8);
        let own = external(&mut object, ".refptr.data", Some(cell));
        let data = external(&mut object, "data", None);
        relocate(&mut object, cell, 0, ADDRESS, data);
        relocate(&mut object, 0, 8, RELATIVE, own);
        relocate(&mut object, 2, 8, RELATIVE, own);
        let several = section(&mut object, ".text$several", ANY, 16);
        external(&mut object, "several", Some(several));
        let text = section(&mut object, ".rdata$several", ANY, 4);
        relocate(&mut object, several, 0, RELATIVE, text);
        let parts = split(&object.write());
        let parts: Vec<_> = (parts.iter())
            .map(|part| Object::read(part).unwrap())
            .collect();
        assert_eq!(parts.len(), 5);
        for part in &parts[1..3] {
            assert!(sections(part).contains(&".rdata$.refptr.data".to_owned()));
            assert!(names(part)[1].contains(&"data".to_owned()));
        }
        assert_eq!(sections(&parts[4]), [".text$several", ".rdata$several"]);
        let rules = parts[4]
            .symbols
            .iter()
            .filter(|one| one.more == More::Section(2));
        assert_eq!(rules.count(), 2);
    }

    #[test]
    fn an_object_with_other_unwind_tables_stays_whole() {
        let mut object = library();
        // No entry, but its place is named.
        let list = object
            .symbols
            .iter()
            .position(|one| *one.name == *b".xdata");
        relocate(&mut object, 0, 12, RELATIVE, list.unwrap());
        let bytes = object.write();
        assert_eq!(split(&bytes), [bytes]);
    }
}
