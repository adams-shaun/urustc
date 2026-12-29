//! Mach-O, the objects of macOS: what the driver writes and reads of them
//! ([`super::object`] does the same of ELF).
//!
//! A symbol's name there is the one of the source after an underscore.

use std::ops::Range;

use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::{MACHO, SECTION};

const HEADER: usize = 32;
/// A segment's command without its sections, and each of those.
const SEGMENT: usize = 72;
const RECORD: usize = 80;
const VERSION: usize = 24;
const SYMTAB: usize = 24;
const COMMANDS: usize = SEGMENT + RECORD + VERSION + SYMTAB;

/// The commands [`around`] writes.
const LC_SEGMENT_64: u32 = 0x19;
const LC_SYMTAB: u32 = 2;
const LC_BUILD_VERSION: u32 = 0x32;

/// The first version of macOS that code for `platform` runs on, as
/// `xx.yy` in two halves: rustc's.
pub fn oldest(platform: Platform) -> (u16, u8) {
    match platform.is_arm() {
        true => (11, 0),
        false => (10, 12),
    }
}

/// The processor's name for Apple's tools.
pub fn architecture(platform: Platform) -> &'static str {
    match platform.is_arm() {
        true => "arm64",
        false => "x86_64",
    }
}

/// [`super::object::around`]: a linker leaves out a section of debugging
/// information, and keeps one that says that it must not be stripped.
pub fn around(platform: Platform, metadata: &[u8], kept: bool) -> (Vec<u8>, Vec<u8>) {
    const DEBUG: u32 = 0x0200_0000;
    const NO_DEAD_STRIP: u32 = 0x1000_0000;
    const OBJECT: u32 = 1;
    const ALL: u32 = 7;
    const MACOS: u32 = 1;
    let (processor, kind) = match platform.is_arm() {
        true => (0x0100_000c, 0),
        false => (0x0100_0007, 3),
    };
    let at = HEADER + COMMANDS;
    let end = (at + metadata.len()).next_multiple_of(8);
    let mut out = Vec::with_capacity(at);
    let words = |out: &mut Vec<u8>, words: &[u32]| {
        words
            .iter()
            .for_each(|word| out.extend_from_slice(&word.to_le_bytes()));
    };
    let name = |out: &mut Vec<u8>, name: &str| {
        let mut field = [0; 16];
        field[..name.len()].copy_from_slice(name.as_bytes());
        out.extend_from_slice(&field);
    };
    out.extend_from_slice(MACHO);
    words(
        &mut out,
        &[processor, kind, OBJECT, 3, COMMANDS as u32, 0, 0],
    );
    words(&mut out, &[LC_SEGMENT_64, (SEGMENT + RECORD) as u32]);
    // The one segment of an object has no name.
    name(&mut out, "");
    for word in [0, metadata.len(), at, metadata.len()] {
        out.extend_from_slice(&(word as u64).to_le_bytes());
    }
    words(&mut out, &[ALL, ALL, 1, 0]);
    name(&mut out, SECTION);
    let (segment, flags) = match kept {
        true => ("__DATA", NO_DEAD_STRIP),
        false => ("__DWARF", DEBUG),
    };
    name(&mut out, segment);
    for word in [0, metadata.len() as u64] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    words(&mut out, &[at as u32, 0, 0, 0, flags, 0, 0, 0]);
    let (major, minor) = oldest(platform);
    let version = u32::from(major) << 16 | u32::from(minor) << 8;
    let build = [LC_BUILD_VERSION, VERSION as u32, MACOS, version, 0, 0];
    words(&mut out, &build);
    // No symbols, after the metadata.
    let table = [LC_SYMTAB, SYMTAB as u32, end as u32, 0, end as u32, 0];
    words(&mut out, &table);
    debug_assert_eq!(out.len(), at);
    (out, vec![0; end - at - metadata.len()])
}

/// [`super::object::content`] of a Mach-O object.
pub fn content(object: &[u8]) -> Option<&[u8]> {
    let file = MachO(object);
    let segment = file.command(LC_SEGMENT_64)?;
    let record = object.get(segment.start + SEGMENT..segment.end)?;
    let (name, rest) = record.split_at_checked(16)?;
    let own = name.strip_prefix(SECTION.as_bytes())?;
    if segment.start != HEADER || own.iter().any(|&byte| byte != 0) {
        return None;
    }
    let length = u64::from_le_bytes(rest.get(24..32)?.try_into().ok()?);
    let at = u32::from_le_bytes(rest.get(32..36)?.try_into().ok()?) as usize;
    object.get(at..at.checked_add(usize::try_from(length).ok()?)?)
}

/// The names of the symbols that `object` defines for others, with their
/// underscores: all, or those that a shared library with it can show.
pub fn definitions(object: &[u8], shown: bool) -> Vec<&[u8]> {
    const EXTERNAL: u8 = 1;
    const HIDDEN: u8 = 0x10;
    /// The bits of a debugging entry, and those of where a symbol is.
    const STAB: u8 = 0xe0;
    const PLACE: u8 = 0x0e;
    const ENTRY: usize = 16;
    let file = MachO(object);
    let Some((symbols, names)) = file.symbols() else {
        return Vec::new();
    };
    let names = &object[names];
    let mut found = Vec::new();
    for symbol in object[symbols].as_chunks::<ENTRY>().0 {
        let kind = symbol[4];
        let common = symbol[8..].iter().any(|&byte| byte != 0);
        let defined = kind & EXTERNAL != 0
            && kind & STAB == 0
            && (kind & PLACE != 0 || common)
            && !(shown && kind & HIDDEN != 0);
        let at = u32::from_le_bytes([symbol[0], symbol[1], symbol[2], symbol[3]]) as usize;
        if let Some(name) = names.get(at..).filter(|_| defined) {
            let end = name.iter().position(|&byte| byte == 0);
            found.push(&name[..end.unwrap_or(name.len())]);
        }
    }
    found
}

/// The bytes of `object`'s symbol names.
pub fn names(object: &[u8]) -> Option<Range<usize>> {
    MachO(object).symbols().map(|(_, names)| names)
}

/// A little-endian 64-bit Mach-O file.
struct MachO<'o>(&'o [u8]);

impl MachO<'_> {
    fn word(&self, at: usize) -> Option<usize> {
        let bytes = self.0.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?) as usize)
    }

    /// Where the first command `wanted` is.
    fn command(&self, wanted: u32) -> Option<Range<usize>> {
        if !self.0.starts_with(MACHO) {
            return None;
        }
        let mut at = HEADER;
        for _ in 0..self.word(16)? {
            let end = at.checked_add(self.word(at + 4)?)?;
            if self.word(at)? == wanted as usize {
                return (end <= self.0.len()).then_some(at..end);
            }
            at = end;
        }
        None
    }

    /// The bytes of the symbol table and of the strings that it takes its
    /// names from.
    fn symbols(&self) -> Option<(Range<usize>, Range<usize>)> {
        let table = self.command(LC_SYMTAB)?;
        let field = |index: usize| self.word(table.start + 8 + 4 * index);
        let (symbols, names) = (field(0)?, field(2)?);
        let symbols = symbols..symbols.checked_add(field(1)?.checked_mul(16)?)?;
        let names = names..names.checked_add(field(3)?)?;
        self.0.get(symbols.clone())?;
        self.0.get(names.clone())?;
        Some((symbols, names))
    }
}
