//! The link for Windows, by MinGW's `gcc` and the GNU linker or LLVM's in its
//! place: what is different from Linux's. [`super::link`] writes the files
//! that these arguments name and starts it.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::link::Inputs;
use super::options::CrateType;
use super::{archive, object};
use urc_frontend_rust::metadata::extent::IMAGE as IMAGE_START;

/// The linker unless `-C linker` names one.
pub const LINKER: &str = "x86_64-w64-mingw32-gcc";

/// The import library of the `raw-dylib` libraries, and the list of what a
/// shared library shows: files beside the unit's object.
pub const IMPORTS: &str = "imports.a";
pub const EXPORTS: &str = "exports.def";

/// What a program is like: its place in memory is chosen at each start,
/// anywhere, and its data is no code. The time of the link is not in it, so
/// that the same sources give the same file.
const IMAGE: [&str; 7] = [
    "-fno-use-linker-plugin",
    "-Wl,--dynamicbase",
    "-Wl,--disable-auto-image-base",
    "-m64",
    "-Wl,--high-entropy-va",
    "-Wl,--nxcompat",
    "-Wl,--no-insert-timestamp",
];

/// The C library and the compiler's, which need one another and Windows'.
const SYSTEM: [&str; 8] = [
    "-lmsvcrt",
    "-lmingwex",
    "-lmingw32",
    "-lgcc",
    "-lmsvcrt",
    "-lmingwex",
    "-luser32",
    "-lkernel32",
];

/// The arguments before the unit's object.
pub fn before() -> impl Iterator<Item = OsString> {
    IMAGE.into_iter().map(OsString::from)
}

/// The arguments after the crates and the libraries that they name. The
/// unwinder is in a program, or in a library of its own where images unwind
/// into one another: if there is one of Rust. The program of a macro crate
/// has none, and starts wherever the compiler does.
pub fn after(inputs: &Inputs<'_>) -> Vec<OsString> {
    let shared = |path: &PathBuf| path.extension().is_some_and(|end| end == "dll");
    let images = inputs.kind == CrateType::Dylib || inputs.archives.iter().any(shared);
    let unwinder: &[&str] = match images {
        true => &["-lgcc_s"],
        false => &["-lgcc_eh", "-l:libpthread.a"],
    };
    let mut args: Vec<OsString> = (unwinder.iter().chain(&SYSTEM))
        .map(OsString::from)
        .collect();
    args.push("-nodefaultlibs".into());
    if inputs.shared() {
        let mut arg = OsString::from("-Wl,--out-implib=");
        arg.push(import_library(inputs.output));
        args.push(arg);
    }
    args
}

/// The file by which others link with the shared library `path`.
pub fn import_library(path: &Path) -> PathBuf {
    let mut name = OsString::from("lib");
    name.push(path.file_name().unwrap_or_default());
    name.push(".a");
    path.with_file_name(name)
}

/// The list of what a shared library shows, `names`, as the linker reads it.
/// Which of them are data, as the objects of `inputs` say, is for its users.
pub fn exported_symbols(names: &[String], inputs: &Inputs<'_>) -> Result<String, String> {
    let mut data = Vec::new();
    let mut search = |object: &[u8]| {
        data.extend(object::data(object).into_iter().map(<[u8]>::to_vec));
    };
    search(inputs.object);
    let own: Vec<_> = object::definitions(inputs.object);
    if !names.iter().all(|name| own.contains(&name.as_bytes())) {
        for path in inputs.archives {
            let explained = |why: String| format!("cannot read {}: {why}", path.display());
            let bytes = std::fs::read(path).map_err(|error| explained(error.to_string()))?;
            if bytes.starts_with(IMAGE_START) {
                continue;
            }
            let members = archive::members(&bytes).map_err(explained)?;
            members.iter().for_each(|(_, member)| search(member));
        }
    }
    let data: HashSet<_> = data.into_iter().collect();
    let mut text = String::from("EXPORTS\n");
    for name in names {
        // One that is a word of the list's is quoted.
        text.push_str(&format!("  \"{name}\""));
        if data.contains(name.as_bytes()) {
            text.push_str(" DATA");
        }
        text.push('\n');
    }
    Ok(text)
}

/// The optional header of an image, from the start of its header, and where
/// that has a number.
const OPTIONAL: u64 = 24;
const IMAGE_BASE: usize = 24;
const CHECKSUM: usize = 64;
const RELOCATIONS: usize = 112 + 5 * 8;

/// The kinds of a base relocation: padding, and an address of 32 bits.
const PADDING: u16 = 0;
const SHORT_ADDRESS: u16 = 3;

/// Takes wrong entries out of the base relocations of `image`, the places
/// that Windows changes when it moves a program. Some versions of the GNU
/// linker, such as 2.41.90, list the offset of each thread variable there. It
/// counts from the start of a section and must stay, or the program reads
/// elsewhere. A program that starts beyond 4 GB has no address of 32 bits, so
/// each entry of that kind is wrong.
pub fn keep_offsets(image: &Path) -> io::Result<()> {
    let mut file = File::options().read(true).write(true).open(image)?;
    let mut start = Vec::new();
    (&mut file).take(2).read_to_end(&mut start)?;
    // `-C linker` may name a program that writes something else.
    match start == IMAGE_START {
        true => repair(&mut file),
        false => Ok(()),
    }
}

fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from(half(bytes, at)) | u32::from(half(bytes, at + 2)) << 16
}

fn read(file: &mut (impl Read + Seek), at: u64, size: usize) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; size];
    file.seek(SeekFrom::Start(at))?;
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn repair(file: &mut (impl Read + Write + Seek)) -> io::Result<()> {
    let header = u64::from(word(&read(file, 0x3c, 4)?, 0));
    let coff = read(file, header, OPTIONAL as usize)?;
    let (sections, size) = (usize::from(half(&coff, 6)), usize::from(half(&coff, 20)));
    let optional = read(file, header + OPTIONAL, size + 40 * sections)?;
    if size < RELOCATIONS + 8 || word(&optional, IMAGE_BASE + 4) == 0 {
        return Ok(());
    }
    let start = word(&optional, RELOCATIONS);
    let length = word(&optional, RELOCATIONS + 4) as usize;
    let (sections, _) = optional[size..].as_chunks::<40>();
    let Some(place) = sections.iter().find_map(|section| {
        let (address, stored) = (word(section, 12), word(section, 16));
        let inside = start.checked_sub(address).filter(|&it| it < stored)?;
        Some(u64::from(word(section, 20) + inside))
    }) else {
        return Ok(());
    };
    let mut table = read(file, place, length)?;
    let mut removed = 0;
    let mut block = 0;
    while block + 8 <= table.len() {
        let end = block + word(&table, block + 4) as usize;
        if end < block + 8 || end > table.len() {
            break;
        }
        for at in (block + 8..end).step_by(2) {
            let entry = half(&table, at);
            if entry >> 12 == SHORT_ADDRESS {
                let padding = PADDING << 12 | entry & 0xfff;
                table[at..at + 2].copy_from_slice(&padding.to_le_bytes());
                removed += u64::from(entry - padding);
            }
        }
        block = end;
    }
    if removed == 0 {
        return Ok(());
    }
    file.seek(SeekFrom::Start(place))?;
    file.write_all(&table)?;
    let checksum = u64::from(word(&optional, CHECKSUM));
    let size = file.seek(SeekFrom::End(0))?;
    if checksum > size {
        // It is the size and the sum of all halves, whose carry is added again.
        let sum = (checksum - size + 0xffff - removed % 0xffff) % 0xffff;
        let sum = if sum == 0 { 0xffff } else { sum };
        file.seek(SeekFrom::Start(header + OPTIONAL + CHECKSUM as u64))?;
        file.write_all(&((sum + size) as u32).to_le_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::link::Inputs;
    use super::super::options::CrateType;
    use super::{after, import_library, repair};
    use std::io::Cursor;
    use std::path::{Path, PathBuf};

    #[test]
    fn only_images_that_unwind_into_others_share_the_unwinder() {
        let shares = |kind, archives: &[PathBuf]| {
            let inputs = Inputs {
                output: "a/b".as_ref(),
                kind,
                exports: None,
                object: &[],
                interface: Some(&[]),
                archives,
                kept: &[],
                native: &[],
                packed: &[],
                provided: "".as_ref(),
            };
            after(&inputs).contains(&"-lgcc_s".into())
        };
        assert!(!shares(CrateType::ProcMacro, &["liba.rlib".into()]));
        assert!(!shares(CrateType::Cdylib, &["liba.rlib".into()]));
        assert!(shares(CrateType::Bin, &["a.dll".into()]));
        assert!(shares(CrateType::Dylib, &[]));
    }

    #[test]
    fn a_library_is_linked_by_the_file_beside_it() {
        assert_eq!(
            import_library("a/b.dll".as_ref()),
            Path::new("a/libb.dll.a")
        );
    }

    /// The checksum of an image without the place of the checksum itself.
    fn checksum(image: &[u8], place: usize) -> u32 {
        let mut sum = 0;
        for (at, half) in image.chunks(2).enumerate() {
            if !(place..place + 4).contains(&(at * 2)) {
                sum += u32::from(u16::from_le_bytes([half[0], half[1]]));
                sum = (sum & 0xffff) + (sum >> 16);
            }
        }
        sum + image.len() as u32
    }

    /// An image at `base` with one section, that of its base relocations.
    fn image(base: u64, entries: [u16; 4]) -> Vec<u8> {
        let mut image = vec![0; 0x210];
        let mut put = |at: usize, bytes: &[u8]| image[at..at + bytes.len()].copy_from_slice(bytes);
        let long = u32::to_le_bytes;
        put(0x3c, &long(0x40));
        put(0x46, &1_u16.to_le_bytes());
        put(0x54, &240_u16.to_le_bytes());
        put(0x58 + 24, &base.to_le_bytes());
        put(0x58 + 152, &[long(0x5000), long(16)].concat());
        let section = [long(16), long(0x5000), long(16), long(0x200)];
        put(0x58 + 240 + 8, &section.concat());
        put(0x200, &[long(0x1000), long(16)].concat());
        put(0x208, &entries.map(u16::to_le_bytes).concat());
        let sum = checksum(&image, 0x98);
        image[0x98..0x9c].copy_from_slice(&long(sum));
        image
    }

    #[test]
    fn no_offset_of_a_thread_variable_is_moved() {
        let repaired = |base, entries| {
            let mut file = Cursor::new(image(base, entries));
            repair(&mut file).expect("an image");
            file.into_inner()
        };
        const HIGH: u64 = 0x1_4000_0000;
        let wrong = [0xa008, 0x3010, 0x3123, 0x0000];
        assert_eq!(
            repaired(HIGH, wrong),
            image(HIGH, [0xa008, 0x0010, 0x0123, 0x0000])
        );
        // An image below 4 GB may have such addresses.
        assert_eq!(repaired(0x40_0000, wrong), image(0x40_0000, wrong));
    }
}
