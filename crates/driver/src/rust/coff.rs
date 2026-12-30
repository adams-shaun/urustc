//! COFF, the objects of Windows: what the driver writes and reads of them
//! ([`super::object`] does the same of ELF).

use std::borrow::Cow;
use std::ops::Range;

use urc_frontend_rust::metadata::extent::{COFF, SECTION};

const HEADER: usize = 20;
/// The first bytes of an object with more sections than two bytes count. The
/// rest of its header is of 32-bit numbers, and so are the sections' in its
/// symbols.
pub const LARGE: &[u8; 28] = b"\0\0\xff\xff\x02\0\x64\x86\0\0\0\0\
    \xc7\xa1\xba\xd1\xee\xba\xa9\x4b\xaf\x20\xfa\xf6\x6a\xa4\xdc\xb8";
const LARGE_HEADER: usize = 56;
/// How many sections any other object can have.
const FEW_SECTIONS: usize = 0x7fff;
/// A section's record, and a symbol's.
const RECORD: usize = 40;
const SYMBOL: usize = 18;
const LARGE_SYMBOL: usize = 20;
const RELOCATION: usize = 10;

/// [`super::object::around`]: a linker leaves out a section with directions
/// for it.
pub fn around(metadata: &[u8], kept: bool) -> (Vec<u8>, Vec<u8>) {
    const INITIALIZED: u32 = 0x40;
    const DIRECTIONS: u32 = 0x200;
    const REMOVE: u32 = 0x800;
    const ONE_BYTE: u32 = 1 << 20;
    const READ: u32 = 0x4000_0000;
    let at = HEADER + RECORD;
    let words = |out: &mut Vec<u8>, words: &[u32]| {
        words
            .iter()
            .for_each(|word| out.extend_from_slice(&word.to_le_bytes()));
    };
    let mut out = Vec::with_capacity(at);
    // One section, and no symbols after it.
    out.extend_from_slice(COFF);
    out.extend_from_slice(&1u16.to_le_bytes());
    words(&mut out, &[0, (at + metadata.len()) as u32, 0, 0]);
    let mut name = [0; 8];
    name[..SECTION.len()].copy_from_slice(SECTION.as_bytes());
    out.extend_from_slice(&name);
    let flags = match kept {
        true => INITIALIZED | READ | ONE_BYTE,
        false => DIRECTIONS | REMOVE | ONE_BYTE,
    };
    let length = metadata.len() as u32;
    words(&mut out, &[0, 0, length, at as u32, 0, 0, 0, flags]);
    debug_assert_eq!(out.len(), at);
    // The names of symbols: no bytes but those of their length.
    (out, 4u32.to_le_bytes().to_vec())
}

/// [`super::object::content`] of a COFF object.
pub fn content(object: &[u8]) -> Option<&[u8]> {
    let file = Coff(object);
    let record = object.get(HEADER..HEADER + RECORD)?;
    let own = record[..8].strip_prefix(SECTION.as_bytes())?;
    if own != [0] || file.word(16)? != 0 {
        return None;
    }
    let (length, at) = (file.word(HEADER + 16)?, file.word(HEADER + 20)?);
    object.get(at..at.checked_add(length)?)
}

/// The classes of symbols: what others name, what they do not, and what
/// stands for another symbol unless something defines it.
pub const EXTERNAL: u8 = 2;
pub const STATIC: u8 = 3;
pub const WEAK_EXTERNAL: u8 = 105;
/// What a weak symbol means that is an alias of another one.
pub const ALIAS: u32 = 3;
/// The backend's marks in the types of symbols, which linkers do not read:
/// that no library shows it, and that it stays in the program unused.
pub const HIDDEN: u16 = 1;
pub const RETAINED: u16 = 2;
/// The type of a function's symbol.
pub const FUNCTION: u16 = 0x20;

/// An object as its parts.
#[derive(Default)]
pub struct Object<'o> {
    pub sections: Vec<Section<'o>>,
    pub symbols: Vec<Symbol<'o>>,
}

#[derive(Clone)]
pub struct Section<'o> {
    pub name: Cow<'o, [u8]>,
    pub flags: u32,
    /// Those of a section without `bytes` are zeros.
    pub size: u32,
    pub bytes: Cow<'o, [u8]>,
    pub relocations: Vec<Relocation>,
}

#[derive(Clone, Copy)]
pub struct Relocation {
    pub at: u32,
    /// Its place among the object's symbols.
    pub symbol: usize,
    pub kind: u16,
}

#[derive(Clone)]
pub struct Symbol<'o> {
    pub name: Cow<'o, [u8]>,
    pub value: u32,
    /// The number of its section, from 1: 0 if another object has it, and
    /// -1 if the value is no place.
    pub section: i32,
    pub kind: u16,
    pub class: u8,
    pub more: More,
}

/// What the format has after a symbol.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum More {
    Nothing,
    /// It names its section, of which a linker takes one of several by this
    /// rule, or 0.
    Section(u8),
    /// It stands for the symbol of this place, with such a meaning.
    Weak(usize, u32),
}

impl<'o> Object<'o> {
    /// The parts of `object`, if it is one of the backend's.
    pub fn read(object: &'o [u8]) -> Option<Self> {
        const MANY: u32 = 0x0100_0000;
        let file = Coff(object);
        let (_, names) = file.symbols()?;
        let half = |at: usize| Some(u16::from_le_bytes(object.get(at..at + 2)?.try_into().ok()?));
        let name = |field: &'o [u8]| -> Option<Cow<'o, [u8]>> {
            let text = match field {
                [0, 0, 0, 0, at @ ..] => {
                    let at = u32::from_le_bytes(at.try_into().ok()?) as usize;
                    object[names.clone()].get(at..)?
                }
                _ => field,
            };
            let end = text.iter().position(|&byte| byte == 0);
            Some(Cow::Borrowed(&text[..end.unwrap_or(text.len())]))
        };
        // The symbols, and where each record's is among them.
        let mut symbols: Vec<Symbol<'_>> = Vec::new();
        let mut place = Vec::new();
        for record in file.records() {
            let word = |bytes: &[u8]| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            let more = match (record.more, record.class) {
                (None, _) => More::Nothing,
                (Some(more), STATIC) => More::Section(more[14]),
                (Some(more), WEAK_EXTERNAL) => More::Weak(word(more) as usize, word(&more[4..])),
                _ => return None,
            };
            place.resize(record.at, usize::MAX);
            place.push(symbols.len());
            symbols.push(Symbol {
                name: name(record.name)?,
                value: record.value,
                section: record.section,
                kind: record.kind,
                class: record.class,
                more,
            });
        }
        for symbol in &mut symbols {
            if let More::Weak(of, _) = &mut symbol.more {
                *of = *place.get(*of)?;
            }
        }
        let (start, count) = file.sections()?;
        let mut sections = Vec::with_capacity(count);
        for at in 0..count {
            let at = start + RECORD * at;
            let record = object.get(at..at + RECORD)?;
            let named = match record[..8].strip_prefix(b"/") {
                Some([b'/', digits @ ..]) => Some(digits.iter().try_fold(0, |sum, &digit| {
                    let digit = match digit {
                        b'A'..=b'Z' => digit - b'A',
                        b'a'..=b'z' => digit - b'a' + 26,
                        b'0'..=b'9' => digit - b'0' + 52,
                        b'+' => 62,
                        b'/' => 63,
                        _ => return None,
                    };
                    Some(sum * 64 + u64::from(digit))
                })?),
                Some(digits) => {
                    let digits = digits.split(|&byte| byte == 0).next()?;
                    Some(std::str::from_utf8(digits).ok()?.parse().ok()?)
                }
                None => None,
            };
            let name = match named {
                Some(at) => {
                    let text = object[names.clone()].get(usize::try_from(at).ok()?..)?;
                    let end = text.iter().position(|&byte| byte == 0)?;
                    Cow::Borrowed(&text[..end])
                }
                None => name(&record[..8])?,
            };
            let (size, from) = (file.word(at + 16)?, file.word(at + 20)?);
            let bytes = match from {
                0 => &[][..],
                from => object.get(from..from.checked_add(size)?)?,
            };
            let flags = file.word(at + 36)? as u32;
            let (mut first, mut asked) = (file.word(at + 24)?, usize::from(half(at + 32)?));
            // With too many to count there, the first one is their count.
            if flags & MANY != 0 {
                asked = file.word(first)?.checked_sub(1)?;
                first += RELOCATION;
            }
            let asked = object.get(first..first.checked_add(asked.checked_mul(RELOCATION)?)?)?;
            let relocations = asked.as_chunks::<RELOCATION>().0.iter().map(|record| {
                let [a, b, c, d, e, f, g, h, i, j] = *record;
                Some(Relocation {
                    at: u32::from_le_bytes([a, b, c, d]),
                    symbol: *place.get(u32::from_le_bytes([e, f, g, h]) as usize)?,
                    kind: u16::from_le_bytes([i, j]),
                })
            });
            sections.push(Section {
                name,
                flags: flags & !MANY,
                size: size as u32,
                bytes: Cow::Borrowed(bytes),
                relocations: relocations.collect::<Option<_>>()?,
            });
        }
        Some(Self { sections, symbols })
    }

    /// The object of these parts.
    pub fn write(&self) -> Vec<u8> {
        const MANY: u32 = 0x0100_0000;
        const FULL: usize = u16::MAX as usize;
        /// The bytes that stand for a name.
        fn field(names: &mut Vec<u8>, name: &[u8]) -> [u8; 8] {
            let mut field = [0; 8];
            if name.len() <= field.len() {
                field[..name.len()].copy_from_slice(name);
            } else {
                // Their length comes before them.
                let at = names.len() as u32 + 4;
                field[4..].copy_from_slice(&at.to_le_bytes());
                names.extend_from_slice(name);
                names.push(0);
            }
            field
        }
        let mut names = Vec::new();
        let mut records = Vec::new();
        let mut contents = Vec::new();
        let large = self.sections.len() > FEW_SECTIONS;
        let header = if large { LARGE_HEADER } else { HEADER };
        let start = header + RECORD * self.sections.len();
        // Where each symbol's record is among them.
        let mut place = Vec::with_capacity(self.symbols.len());
        let mut count = 0;
        for symbol in &self.symbols {
            place.push(count);
            count += 1 + u32::from(symbol.more != More::Nothing);
        }
        let mut out = Vec::with_capacity(start);
        // The other numbers of the header are known at the end.
        if large {
            out.extend_from_slice(LARGE);
            out.resize(LARGE_HEADER - 12, 0);
            out.extend_from_slice(&(self.sections.len() as u32).to_le_bytes());
        } else {
            out.extend_from_slice(COFF);
            out.extend_from_slice(&(self.sections.len() as u16).to_le_bytes());
        }
        out.resize(header, 0);
        for section in &self.sections {
            let relocations = &section.relocations;
            let many = relocations.len() >= FULL;
            let bytes = match section.bytes.len() {
                0 => 0,
                _ => start + contents.len(),
            };
            contents.extend_from_slice(&section.bytes);
            let first = match relocations.len() {
                0 => 0,
                _ => start + contents.len(),
            };
            if many {
                let count = relocations.len() as u32 + 1;
                contents.extend_from_slice(&count.to_le_bytes());
                contents.extend_from_slice(&[0; RELOCATION - 4]);
            }
            for asked in relocations {
                contents.extend_from_slice(&asked.at.to_le_bytes());
                contents.extend_from_slice(&place[asked.symbol].to_le_bytes());
                contents.extend_from_slice(&asked.kind.to_le_bytes());
            }
            let mut name = field(&mut names, &section.name);
            if section.name.len() > name.len() {
                let at = u32::from_le_bytes([name[4], name[5], name[6], name[7]]);
                // More digits than seven do not occur in a part of a crate.
                let digits = format!("/{at}");
                name = [0; 8];
                let shown = digits.len().min(name.len());
                name[..shown].copy_from_slice(&digits.as_bytes()[..shown]);
            }
            out.extend_from_slice(&name);
            for word in [0, 0, section.size as usize, bytes, first, 0] {
                out.extend_from_slice(&(word as u32).to_le_bytes());
            }
            let shown = relocations.len().min(FULL) as u32;
            out.extend_from_slice(&shown.to_le_bytes());
            let flags = section.flags | if many { MANY } else { 0 };
            out.extend_from_slice(&flags.to_le_bytes());
        }
        for symbol in &self.symbols {
            records.extend_from_slice(&field(&mut names, &symbol.name));
            records.extend_from_slice(&symbol.value.to_le_bytes());
            let section = symbol.section.to_le_bytes();
            records.extend_from_slice(if large { &section } else { &section[..2] });
            records.extend_from_slice(&symbol.kind.to_le_bytes());
            let mut next = [0; SYMBOL];
            match symbol.more {
                More::Nothing => {
                    records.extend_from_slice(&[symbol.class, 0]);
                    continue;
                }
                More::Section(rule) => {
                    if let Some(section) = self.sections.get(symbol.section as usize - 1) {
                        let relocations = section.relocations.len().min(FULL) as u16;
                        next[..4].copy_from_slice(&section.size.to_le_bytes());
                        next[4..6].copy_from_slice(&relocations.to_le_bytes());
                    }
                    next[14] = rule;
                }
                More::Weak(of, meaning) => {
                    next[..4].copy_from_slice(&place[of].to_le_bytes());
                    next[4..8].copy_from_slice(&meaning.to_le_bytes());
                }
            }
            records.extend_from_slice(&[symbol.class, 1]);
            records.extend_from_slice(&next);
            records.extend_from_slice(if large {
                &[0; LARGE_SYMBOL - SYMBOL]
            } else {
                &[]
            });
        }
        let symbols = (start + contents.len()) as u32;
        let at = if large { LARGE_HEADER - 8 } else { 8 };
        out[at..at + 4].copy_from_slice(&symbols.to_le_bytes());
        out[at + 4..at + 8].copy_from_slice(&count.to_le_bytes());
        out.append(&mut contents);
        out.append(&mut records);
        out.extend_from_slice(&(names.len() as u32 + 4).to_le_bytes());
        out.append(&mut names);
        out
    }
}

/// The names of the symbols that `object` defines for others: all, or those
/// that a shared library with it can show.
pub fn definitions(object: &[u8], shown: bool) -> Vec<&[u8]> {
    let found = defined(object).into_iter();
    let found = found.filter(|symbol| !shown || !symbol.is_hidden);
    found.map(|symbol| symbol.name).collect()
}

/// The names of those that are no code.
pub fn data(object: &[u8]) -> Vec<&[u8]> {
    const CODE: usize = 0x20;
    let file = Coff(object);
    let (start, _) = file.sections().unwrap_or_default();
    let is_code = |section: usize| {
        let at = start + RECORD * section.wrapping_sub(1);
        file.word(at.wrapping_add(36)).unwrap_or_default() & CODE != 0
    };
    let found = defined(object).into_iter();
    let found = found.filter(|symbol| !is_code(symbol.section));
    found.map(|symbol| symbol.name).collect()
}

/// A symbol that an object defines for others.
struct Defined<'o> {
    name: &'o [u8],
    /// The number of its section, from 1, or 0 if a linker makes one for it.
    section: usize,
    is_hidden: bool,
}

fn defined(object: &[u8]) -> Vec<Defined<'_>> {
    let file = Coff(object);
    let Some((_, names)) = file.symbols() else {
        return Vec::new();
    };
    let names = &object[names];
    let mut found = Vec::new();
    for symbol in file.records() {
        let defined = match symbol.class {
            EXTERNAL => symbol.section != 0 || symbol.value != 0,
            WEAK_EXTERNAL => (symbol.more).is_some_and(|more| u32::from(more[4]) == ALIAS),
            _ => false,
        };
        if !defined {
            continue;
        }
        let name = match *symbol.name {
            [0, 0, 0, 0, a, b, c, d] => {
                let at = u32::from_le_bytes([a, b, c, d]);
                names.get(at as usize..).unwrap_or_default()
            }
            _ => symbol.name,
        };
        let end = name.iter().position(|&byte| byte == 0);
        let name = &name[..end.unwrap_or(name.len())];
        // The backend's own: a weak symbol's definition, and the cells with
        // the addresses of other images' data.
        if !name.starts_with(b".weak.") && !name.starts_with(b".refptr.") {
            found.push(Defined {
                name,
                section: usize::try_from(symbol.section).unwrap_or(usize::MAX),
                is_hidden: symbol.kind & HIDDEN != 0,
            });
        }
    }
    found
}

/// The bytes of `object`'s long names, those of more than eight bytes.
pub fn names(object: &[u8]) -> Option<Range<usize>> {
    Coff(object).symbols().map(|(_, names)| names)
}

/// A COFF object for x86-64.
#[derive(Clone, Copy)]
struct Coff<'o>(&'o [u8]);

/// A symbol as its record has it.
struct Record<'o> {
    /// The record's number.
    at: usize,
    name: &'o [u8; 8],
    value: u32,
    section: i32,
    kind: u16,
    class: u8,
    /// What the format has after it, in a record's place.
    more: Option<&'o [u8]>,
}

/// Whether `object` is for x86-64 Windows, of either kind.
pub fn is_object(object: &[u8]) -> bool {
    object.starts_with(COFF) || object.starts_with(LARGE)
}

impl<'o> Coff<'o> {
    fn word(&self, at: usize) -> Option<usize> {
        let bytes = self.0.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?) as usize)
    }

    fn is_large(&self) -> bool {
        self.0.starts_with(LARGE)
    }

    /// Where the sections' records begin, and how many there are.
    fn sections(&self) -> Option<(usize, usize)> {
        match self.is_large() {
            true => Some((LARGE_HEADER, self.word(LARGE_HEADER - 12)?)),
            false => Some((HEADER, self.word(0)? >> 16)),
        }
    }

    fn symbol_size(&self) -> usize {
        match self.is_large() {
            true => LARGE_SYMBOL,
            false => SYMBOL,
        }
    }

    /// The bytes of the symbols, and of the long names after them, which
    /// begin with their length.
    fn symbols(&self) -> Option<(Range<usize>, Range<usize>)> {
        if !is_object(self.0) {
            return None;
        }
        let at = if self.is_large() { LARGE_HEADER - 8 } else { 8 };
        let (start, count) = (self.word(at)?, self.word(at + 4)?);
        let names = start.checked_add(count.checked_mul(self.symbol_size())?)?;
        let end = names.checked_add(self.word(names)?)?;
        self.0.get(names..end)?;
        Some((start..names, names..end))
    }

    fn records(self) -> impl Iterator<Item = Record<'o>> {
        let (symbols, _) = self.symbols().unwrap_or_default();
        let mut records = self.0[symbols].chunks_exact(self.symbol_size()).enumerate();
        std::iter::from_fn(move || {
            let (at, record) = records.next()?;
            let (named, rest) = record.split_first_chunk()?;
            let (value, rest) = rest.split_first_chunk()?;
            let (section, rest) = match *rest {
                [a, b, c, d, ref rest @ ..] if rest.len() == 4 => {
                    (i32::from_le_bytes([a, b, c, d]), rest)
                }
                [a, b, ref rest @ ..] => (i32::from(i16::from_le_bytes([a, b])), rest),
                _ => return None,
            };
            let &[low, high, class, count] = rest else {
                return None;
            };
            let more = (0..count).filter_map(|_| records.next()).last();
            Some(Record {
                at,
                name: named,
                value: u32::from_le_bytes(*value),
                section,
                kind: u16::from_le_bytes([low, high]),
                class,
                more: more.map(|(_, record)| record),
            })
        })
    }
}
