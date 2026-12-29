//! A custom section may have any name but those of the sections that linkers
//! read and write.

/// An empty name is one too.
#[unsafe(link_section = "")]
static UNNAMED: [u8; 4] = *b"none";

/// Linkers write `name` and `reloc.CODE`, but this is another section.
#[unsafe(link_section = "names")]
static NAMES: [u8; 2] = *b"ab";

#[unsafe(link_section = "relocations")]
static RELOCATIONS: [u8; 2] = *b"cd";

#[cfg(symbol_names)]
#[unsafe(link_section = "name")]
static WRONG: [u8; 2] = *b"no";

#[cfg(linker_data)]
#[unsafe(link_section = "linking")]
static WRONG: [u8; 2] = *b"no";

#[cfg(code_relocations)]
#[unsafe(link_section = "reloc.CODE")]
static WRONG: [u8; 2] = *b"no";

#[cfg(tools)]
#[unsafe(link_section = "producers")]
static WRONG: [u8; 2] = *b"no";

#[cfg(features)]
#[unsafe(link_section = "target_features")]
static WRONG: [u8; 2] = *b"no";

fn main() {
    println!("{:?} {:?} {:?}", UNNAMED, NAMES, RELOCATIONS);
}
