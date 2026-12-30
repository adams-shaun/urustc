//! The import library of a link for Windows: the symbols of the `raw-dylib`
//! libraries, of which no file says what they have. It is an archive as
//! binutils' `dlltool` writes one, which each linker of MinGW reads.
//!
//! A library's members are, by the order of their names, its descriptor, one
//! for each symbol and the end of its tables. Linkers put `.idata`'s parts
//! together in that order. A symbol's member is taken by a link that needs
//! the symbol, and names the descriptor, and that one the end.

use super::archive::Entry;
use super::coff::{self, More, Object, Relocation, Section, Symbol};
use urc_frontend_rust::metadata::link::{Import, NativeLibrary};

/// The sections of the import tables: the descriptors, the names or numbers
/// of the symbols, their addresses, which start as those and which the loader
/// writes, the symbols' names, and the libraries'.
const DESCRIPTORS: &str = ".idata$2";
const LOOKUP: &str = ".idata$4";
const ADDRESSES: &str = ".idata$5";
const HINTS: &str = ".idata$6";
const NAMES: &str = ".idata$7";
const TEXT: &str = ".text";

/// One of `raw`'s libraries, by the name of its file, with what `raw` import
/// of it, each once.
struct Library<'l> {
    file: String,
    imports: Vec<&'l Import>,
}

fn libraries(raw: &[NativeLibrary]) -> Vec<Library<'_>> {
    let mut found: Vec<Library<'_>> = Vec::new();
    for library in raw.iter().filter(|library| library.is_raw) {
        let file = match library.verbatim {
            true => library.name.clone(),
            false => format!("{}.dll", library.name),
        };
        match found.iter_mut().find(|known| known.file == file) {
            Some(known) => known.imports.extend(&library.imports),
            None => found.push(Library {
                file,
                imports: library.imports.iter().collect(),
            }),
        }
    }
    for library in &mut found {
        (library.imports).sort_unstable_by_key(|import| (&import.name, import.ordinal));
        library.imports.dedup_by_key(|import| &import.name);
    }
    found.retain(|library| !library.imports.is_empty());
    found
}

/// The members of the import library of `raw`'s `raw-dylib` libraries, if
/// there are any. A table is of one archive only, so that a program can have
/// several: `unique` is a number that no other one has.
pub fn members(raw: &[NativeLibrary], unique: u128) -> Vec<Entry<'static>> {
    let mut members = Vec::new();
    for (at, library) in libraries(raw).iter().enumerate() {
        // The name must be one of a symbol, and no other library's.
        let plain = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
        let word: String = library.file.chars().map(plain).collect();
        let head = format!("_urustc_head_{unique:x}_{at}_{word}");
        let end = format!("_urustc_end_{unique:x}_{at}_{word}");
        let mut member = |part: String, object: Object<'_>, defines: Vec<&str>| {
            members.push(Entry {
                name: format!("i{at:04}{part}.o"),
                parts: vec![object.write().into()],
                defines: (defines.into_iter())
                    .map(|name| name.as_bytes().to_vec())
                    .collect(),
            });
        };
        member("h".into(), descriptor(&head, &end), vec![&head]);
        for (i, import) in library.imports.iter().enumerate() {
            let cell = format!("__imp_{}", import.name);
            let defines = match import.is_function {
                true => vec![import.name.as_str(), &cell],
                false => vec![cell.as_str()],
            };
            member(format!("s{i:06}"), imported(&head, &cell, import), defines);
        }
        member("t".into(), table_end(&end, &library.file), vec![&end]);
    }
    members
}

/// The descriptor of a library: the places of its tables and of its name.
fn descriptor(head: &str, end: &str) -> Object<'static> {
    let mut object = Object::default();
    let own = section(&mut object, DESCRIPTORS, vec![0; 20]);
    let lookup = section(&mut object, LOOKUP, Vec::new());
    let addresses = section(&mut object, ADDRESSES, Vec::new());
    symbol(&mut object, head, Some(own));
    let end = symbol(&mut object, end, None);
    relocate(&mut object, own, 0, ADDRESS, lookup);
    relocate(&mut object, own, 12, ADDRESS, end);
    relocate(&mut object, own, 16, ADDRESS, addresses);
    object
}

/// The end of a library's tables, and its name.
fn table_end(end: &str, file: &str) -> Object<'static> {
    let mut object = Object::default();
    section(&mut object, LOOKUP, vec![0; 8]);
    section(&mut object, ADDRESSES, vec![0; 8]);
    let name = even([file.as_bytes(), &[0]].concat());
    let own = section(&mut object, NAMES, name);
    symbol(&mut object, end, Some(own));
    object
}

/// One symbol: its place `cell` in the tables, and code that jumps to where a
/// function is.
fn imported(head: &str, cell: &str, import: &Import) -> Object<'static> {
    // jmp *cell(%rip)
    const JUMP: [u8; 8] = [0xff, 0x25, 0, 0, 0, 0, 0x90, 0x90];
    const NUMBERED: u64 = 1 << 63;
    let mut object = Object::default();
    let entry = match import.ordinal {
        Some(ordinal) => (NUMBERED | u64::from(ordinal)).to_le_bytes(),
        None => [0; 8],
    };
    let text = (import.is_function).then(|| section(&mut object, TEXT, JUMP.to_vec()));
    let library = section(&mut object, NAMES, vec![0; 4]);
    let addresses = section(&mut object, ADDRESSES, entry.to_vec());
    let lookup = section(&mut object, LOOKUP, entry.to_vec());
    let head = symbol(&mut object, head, None);
    relocate(&mut object, library, 0, ADDRESS, head);
    if import.ordinal.is_none() {
        // The place where the library may have the name comes first: unknown.
        let name = [&[0, 0][..], import.name.as_bytes(), &[0]].concat();
        let name = section(&mut object, HINTS, even(name));
        relocate(&mut object, addresses, 0, ADDRESS, name);
        relocate(&mut object, lookup, 0, ADDRESS, name);
    }
    let cell = symbol(&mut object, cell, Some(addresses));
    if let Some(text) = text {
        symbol(&mut object, &import.name, Some(text));
        relocate(&mut object, text, 2, RELATIVE, cell);
    }
    object
}

fn even(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes.resize(bytes.len().next_multiple_of(2), 0);
    bytes
}

/// `IMAGE_REL_AMD64_ADDR32NB`, a place in the image, and
/// `IMAGE_REL_AMD64_REL32`.
const ADDRESS: u16 = 3;
const RELATIVE: u16 = 4;

/// Adds a section with its symbol, whose place the result is.
fn section(object: &mut Object<'_>, name: &'static str, bytes: Vec<u8>) -> usize {
    // CNT_CODE | ALIGN_4BYTES | MEM_EXECUTE | MEM_READ
    const CODE: u32 = 0x6030_0020;
    // CNT_INITIALIZED_DATA | MEM_READ | MEM_WRITE, and the alignment.
    const DATA: u32 = 0xc000_0040;
    let align = match name {
        LOOKUP | ADDRESSES => 4u32,
        HINTS | NAMES => 2,
        _ => 3,
    };
    object.sections.push(Section {
        name: name.as_bytes().into(),
        flags: if name == TEXT {
            CODE
        } else {
            DATA | align << 20
        },
        size: bytes.len() as u32,
        bytes: bytes.into(),
        relocations: Vec::new(),
    });
    let number = object.sections.len() as i32;
    add(object, name, number, coff::STATIC)
}

/// Adds the symbol `name`, at the start of the section that `of` is in, or
/// another object's.
fn symbol(object: &mut Object<'_>, name: &str, of: Option<usize>) -> usize {
    let section = of.map_or(0, |of| object.symbols[of].section);
    add(object, name, section, coff::EXTERNAL)
}

fn add(object: &mut Object<'_>, name: &str, section: i32, class: u8) -> usize {
    let code = section > 0 && *object.sections[section as usize - 1].name == *TEXT.as_bytes();
    object.symbols.push(Symbol {
        name: name.as_bytes().to_vec().into(),
        value: 0,
        section,
        kind: if code && class == coff::EXTERNAL {
            coff::FUNCTION
        } else {
            0
        },
        class,
        more: More::Nothing,
    });
    object.symbols.len() - 1
}

fn relocate(object: &mut Object<'_>, section: usize, at: u32, kind: u16, symbol: usize) {
    let section = object.symbols[section].section as usize - 1;
    let relocation = Relocation { at, symbol, kind };
    object.sections[section].relocations.push(relocation);
}

#[cfg(test)]
mod tests {
    use super::members;
    use crate::rust::object;
    use urc_frontend_rust::metadata::link::{Import, NativeLibrary};

    fn library(name: &str, verbatim: bool, imports: &[(&str, Option<u16>)]) -> NativeLibrary {
        let import = |&(name, ordinal): &(&str, Option<u16>)| Import {
            name: name.to_owned(),
            ordinal,
            is_function: name != "data",
        };
        NativeLibrary {
            name: name.into(),
            verbatim,
            is_raw: true,
            imports: imports.iter().map(import).collect(),
            ..NativeLibrary::default()
        }
    }

    #[test]
    fn each_symbol_has_a_member_between_a_librarys_ends() {
        let libraries = [
            library("a", false, &[("g", None), ("data", None)]),
            library("a.dll", true, &[("f", Some(9)), ("g", None)]),
            library("empty", false, &[]),
        ];
        let members = members(&libraries, 7);
        let names: Vec<_> = members.iter().map(|member| member.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "i0000h.o",
                "i0000s000000.o",
                "i0000s000001.o",
                "i0000s000002.o",
                "i0000t.o"
            ]
        );
        assert!(names.is_sorted());
        for member in &members {
            let bytes = member.parts.concat();
            let mut defined = object::definitions(&bytes);
            let mut said: Vec<_> = member.defines.iter().map(Vec::as_slice).collect();
            defined.sort_unstable();
            said.sort_unstable();
            assert_eq!(defined, said, "{}", member.name);
        }
        let data: [&[u8]; 1] = [b"__imp_data"];
        assert_eq!(members[1].defines, data);
        let numbered = members[2].parts.concat();
        let entry = [9, 0, 0, 0, 0, 0, 0, 0x80];
        assert_eq!(numbered.windows(8).filter(|w| *w == entry).count(), 2);
    }
}
