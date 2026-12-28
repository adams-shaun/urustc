//! Archives: a library's (`.rlib`) holds its metadata and one or more
//! objects, a static library's the objects of many. The symbol index lets the
//! linker select only the members it needs.

use super::object;
use urc_common::archive_h;
use urc_common::compat::byte_string::ByteString;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::{ARCHIVE, HEADER, MEMBER};

/// The object's member name.
const OBJECT: &str = "unit.o";

/// A member of an archive to write.
pub struct Entry<'e> {
    pub name: String,
    /// Its bytes, one part after another.
    pub parts: Vec<&'e [u8]>,
    /// The symbols that a linker takes it for.
    pub defines: Vec<Vec<u8>>,
}

impl Entry<'_> {
    fn length(&self) -> usize {
        self.parts.iter().map(|part| part.len()).sum()
    }
}

/// The archive of a library's `metadata` and `code`.
pub fn library(platform: Platform, metadata: &[u8], code: &[u8]) -> Result<Vec<u8>, String> {
    with_members(platform, metadata, code, &[])
}

/// The archive of a library whose object is in several members: `code`, and
/// `members`.
pub fn with_members(
    platform: Platform,
    metadata: &[u8],
    code: &[u8],
    members: &[Vec<u8>],
) -> Result<Vec<u8>, String> {
    // An object of its own, as linkers read every member as one.
    let (before, after) = object::around(platform, metadata, false);
    let mut entries = vec![Entry {
        name: MEMBER.to_owned(),
        parts: vec![&before, metadata, &after],
        defines: Vec::new(),
    }];
    let object = |name: String, bytes| Entry {
        name,
        parts: vec![bytes],
        defines: (object::definitions(bytes).iter())
            .map(|name| name.to_vec())
            .collect(),
    };
    entries.push(object(OBJECT.to_owned(), code));
    let parts = members.iter().enumerate();
    entries.extend(parts.map(|(i, bytes)| object(format!("part{i}.o"), bytes)));
    write(&entries)
}

/// The archive of `entries`. Its index has each symbol that a member defines,
/// with the place where the member begins.
pub fn write(entries: &[Entry<'_>]) -> Result<Vec<u8>, String> {
    /// How long a name that a header states can be.
    const SHORT: usize = 15;
    // Longer names are in a member of their own.
    let mut long = Vec::new();
    let names: Vec<String> = (entries.iter())
        .map(|entry| match entry.name.len() <= SHORT {
            true => format!("{}/", entry.name),
            false => {
                let at = long.len();
                long.extend_from_slice(entry.name.as_bytes());
                long.extend_from_slice(b"/\n");
                format!("/{at}")
            }
        })
        .collect();
    let symbols = || entries.iter().flat_map(|entry| &entry.defines);
    let text: usize = symbols().map(|name| name.len() + 1).sum();
    let count = symbols().count();
    let index = 4 + 4 * count + text;
    let after = |at: usize, length: usize| at + HEADER + length + length % 2;
    let mut offset = after(ARCHIVE.len(), index);
    if !long.is_empty() {
        offset = after(offset, long.len());
    }
    // The index: how many symbols there are, the offset of the member that
    // defines each, and their names.
    let mut table = Vec::with_capacity(index);
    let number = |value: usize| u32::try_from(value).map(u32::to_be_bytes);
    let large = |_| "an archive cannot be larger than 4 GiB".to_owned();
    table.extend_from_slice(&number(count).map_err(large)?);
    for entry in entries {
        let place = number(offset).map_err(large)?;
        for _ in &entry.defines {
            table.extend_from_slice(&place);
        }
        offset = after(offset, entry.length());
    }
    for name in symbols() {
        table.extend_from_slice(name);
        table.push(0);
    }
    let mut out = Vec::with_capacity(offset);
    out.extend_from_slice(ARCHIVE);
    member(&mut out, "/", &[&table]);
    if !long.is_empty() {
        member(&mut out, "//", &[&long]);
    }
    for (entry, name) in entries.iter().zip(&names) {
        member(&mut out, name, &entry.parts);
    }
    debug_assert_eq!(out.len(), offset);
    Ok(out)
}

/// Appends member `name`: name, time, owner, group, mode, size and the
/// header's end, then its bytes in `parts`, padded to an even length.
fn member(out: &mut Vec<u8>, name: &str, parts: &[&[u8]]) {
    let length: usize = parts.iter().map(|part| part.len()).sum();
    let header = format!(
        "{name:<16}{:<12}{:<6}{:<6}{:<8}{length:<10}`\n",
        0, 0, 0, 644
    );
    out.extend_from_slice(header.as_bytes());
    parts.iter().for_each(|part| out.extend_from_slice(part));
    if length % 2 == 1 {
        out.push(b'\n');
    }
}

/// The members of the archive `bytes` and their names, but for its index.
pub fn members(bytes: &[u8]) -> Result<Vec<(String, &[u8])>, String> {
    const MEMORY: &str = "the compiler is out of memory";
    let (mut found, mut error) = (Vec::new(), ByteString::new());
    if !archive_h::members(bytes, &mut found, &mut error).map_err(|_| MEMORY)? {
        return Err(String::from_utf8_lossy(error.as_bytes()).into_owned());
    }
    let member = |member: &archive_h::Member| {
        let name = String::from_utf8_lossy(member.name.as_bytes()).into_owned();
        (name, &bytes[member.offset..member.offset + member.size])
    };
    Ok(found.iter().map(member).collect())
}

#[cfg(test)]
mod tests {
    use super::{Entry, Platform, library, members, write};

    #[test]
    fn members_are_even() {
        let bytes = library(Platform::X86_64Linux, b"xyz", b"").unwrap();
        // The index has no symbol: its count alone.
        assert_eq!(&bytes[8..10], b"/ ");
        assert_eq!(&bytes[72..82], b"lib.rmeta/");
        // An object, which starts with its header.
        assert_eq!(&bytes[132..136], b"\x7fELF");
        assert_eq!(&bytes[196..199], b"xyz");
        let object = bytes.len() - 60;
        assert_eq!(&bytes[object..object + 7], b"unit.o/");
        assert_eq!(object % 2, 0);
    }

    #[test]
    fn members_read_back() {
        let entry = |name: &str, bytes: &'static [u8], defines: &[&str]| Entry {
            name: name.into(),
            parts: vec![bytes],
            defines: defines.iter().map(|name| name.as_bytes().into()).collect(),
        };
        let bytes = write(&[
            entry("short.o", b"abc", &["one"]),
            entry("a-name-of-many-letters.o", b"de", &["two", "three"]),
            entry("another-name-of-many-letters.o", b"", &[]),
        ])
        .unwrap();
        let expected: [(&str, &[u8]); 3] = [
            ("short.o", b"abc"),
            ("a-name-of-many-letters.o", b"de"),
            ("another-name-of-many-letters.o", b""),
        ];
        let found = members(&bytes).unwrap();
        let found: Vec<_> = (found.iter())
            .map(|(name, bytes)| (name.as_str(), *bytes))
            .collect();
        assert_eq!(found, expected);
        // The index says where the member of each symbol begins.
        let place = |at: usize| {
            let at = 68 + 4 * at;
            u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
        };
        assert_eq!(place(0), 3);
        assert_eq!(&bytes[place(1)..place(1) + 8], b"short.o/");
        assert_eq!(&bytes[place(2)..place(2) + 3], b"/0 ");
        assert_eq!(place(2), place(3));
        assert_eq!(&bytes[84..98], b"one\0two\0three\0");
        assert!(members(b"!<arch>\nshort").is_err());
    }
}
