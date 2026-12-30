//! Where a file holds an artifact: it is one, or the section of an
//! object that is the artifact, or a library archive with either as a
//! member. A linked host of procedural macros is such an object.

use std::fs::File;
use std::io;
use std::path::Path;

/// How many bytes are read to find an artifact's directory: more than
/// any preamble (an identity, a profile, the directory).
const PREAMBLE_READ: u64 = 4096;

/// An archive's first bytes, its members' header size and the name of
/// the member that is the artifact.
pub const ARCHIVE: &[u8; 8] = b"!<arch>\n";
pub const HEADER: usize = 60;
pub const MEMBER: &str = "lib.rmeta";

/// An object's first bytes (a little-endian ELF64 one's) and the name of
/// the section that is the artifact.
pub const OBJECT: &[u8; 6] = b"\x7fELF\x02\x01";
pub const SECTION: &str = ".urustc";

/// The first bytes of a little-endian 64-bit Mach-O file, whose section
/// [`SECTION`] is the artifact.
pub const MACHO: &[u8; 4] = b"\xcf\xfa\xed\xfe";

/// The first bytes of an object for 64-bit Windows, which say its processor,
/// and those of a program or library linked for Windows. Both have a section
/// [`SECTION`] that is the artifact.
pub const COFF: &[u8; 2] = b"\x64\x86";
pub const IMAGE: &[u8; 2] = b"MZ";

/// A WebAssembly module's first bytes: its magic number and version. The
/// artifact is the content of its custom section [`SECTION`].
pub const MODULE: &[u8; 8] = b"\0asm\x01\0\0\0";

/// The container format of an artifact file on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Container {
    /// Raw metadata stub (`.rmeta`).
    Metadata,
    /// Static library archive (`.rlib`).
    Archive,
    /// Shared object (`.so` dylib or procedural-macro host) or a linked
    /// WebAssembly module.
    Object,
}

/// What tells a file from the one that was there before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stat {
    pub length: u64,
    /// When it was written, in nanoseconds.
    pub modified: u128,
    /// Zero where the host does not say.
    pub inode: u64,
}

impl Stat {
    pub fn of(about: &std::fs::Metadata) -> Stat {
        #[cfg(unix)]
        let inode = std::os::unix::fs::MetadataExt::ino(about);
        #[cfg(not(unix))]
        let inode = 0;
        let modified = about.modified().ok();
        let modified = modified.and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok());
        Stat {
            length: about.len(),
            modified: modified.map_or(0, |since| since.as_nanos()),
            inode,
        }
    }
}

/// An artifact's bytes in its file.
pub struct Extent {
    pub file: File,
    pub stat: Stat,
    pub base: u64,
    pub len: u64,
    /// Where an archive's next member starts.
    pub member_end: Option<u64>,
    pub container: Container,
}

impl Extent {
    pub fn open(path: &Path) -> Result<Extent, String> {
        let describe = |error: io::Error| error.to_string();
        let file = File::open(path).map_err(describe)?;
        let stat = Stat::of(&file.metadata().map_err(describe)?);
        let len = stat.length;
        let mut extent = Extent {
            file,
            stat,
            base: 0,
            len,
            member_end: None,
            container: Container::Metadata,
        };
        let mut magic = [0; ARCHIVE.len()];
        if len >= magic.len() as u64 {
            extent.read(&mut magic, 0)?;
        }
        if &magic == ARCHIVE {
            extent.container = Container::Archive;
            (extent.base, extent.len) = extent.member()?;
            extent.member_end = Some(extent.base + extent.len + extent.len % 2);
            extent.read(&mut magic, 0)?;
        } else if [&OBJECT[..], MACHO, COFF, IMAGE, MODULE]
            .iter()
            .any(|&start| magic.starts_with(start))
        {
            extent.container = Container::Object;
        }
        let section = match &magic {
            MODULE => Some(extent.custom_section()?),
            magic if magic.starts_with(OBJECT) => Some(extent.section()?),
            magic if magic.starts_with(MACHO) => Some(extent.macho_section()?),
            magic if magic.starts_with(COFF) => Some(extent.coff_section(0)?),
            magic if magic.starts_with(IMAGE) => Some(extent.image_section()?),
            _ => None,
        };
        if let Some((at, len)) = section {
            (extent.base, extent.len) = (extent.base + at, len);
        }
        Ok(extent)
    }

    /// Where the object's artifact starts, and its length.
    fn section(&self) -> Result<(u64, u64), String> {
        const HEADER: usize = 64;
        const RECORD: usize = 64;
        let malformed = || String::from("a malformed object");
        let word = |bytes: &[u8], at: usize, len: usize| {
            let mut word = [0; 8];
            word[..len].copy_from_slice(&bytes[at..at + len]);
            u64::from_le_bytes(word)
        };
        let mut header = [0; HEADER];
        self.read(&mut header, 0)?;
        let (table, size) = (word(&header, 0x28, 8), word(&header, 0x3a, 2));
        let (count, names) = (word(&header, 0x3c, 2), word(&header, 0x3e, 2));
        let end = table.checked_add(size * count);
        if size != RECORD as u64 || names >= count || end.is_none_or(|end| end > self.len) {
            return Err(malformed());
        }
        let mut records = vec![0; RECORD * count as usize];
        self.read(&mut records, table)?;
        let extent = |record: &[u8]| {
            let (at, len) = (word(record, 0x18, 8), word(record, 0x20, 8));
            let end = at.checked_add(len);
            end.filter(|&end| end <= self.len).map(|_| (at, len))
        };
        let (at, len) =
            extent(&records[RECORD * names as usize..][..RECORD]).ok_or_else(malformed)?;
        let mut names = vec![0; len as usize];
        self.read(&mut names, at)?;
        let mut records = records.as_chunks::<RECORD>().0.iter();
        let found = records.find(|&record| {
            let name = names.get(word(record, 0, 4) as usize..).unwrap_or_default();
            name.strip_prefix(SECTION.as_bytes())
                .is_some_and(|rest| rest.first() == Some(&0))
        });
        let found = found.ok_or("the object has no urustc metadata")?;
        extent(found).ok_or_else(malformed)
    }

    /// Where the Mach-O file's artifact starts, and its length. A command
    /// begins with its kind and its length, and a segment's lists the
    /// sections in it.
    fn macho_section(&self) -> Result<(u64, u64), String> {
        const HEADER: usize = 32;
        const SEGMENT: usize = 72;
        const RECORD: usize = 80;
        const LC_SEGMENT_64: usize = 0x19;
        let malformed = || String::from("a malformed object");
        let word = |bytes: &[u8], at: usize| -> Option<usize> {
            let word = bytes.get(at..at + 4)?.try_into().ok()?;
            Some(u32::from_le_bytes(word) as usize)
        };
        let mut header = [0; HEADER];
        self.read(&mut header, 0)?;
        let length = word(&header, 20).filter(|&len| (HEADER + len) as u64 <= self.len);
        let mut commands = vec![0; length.ok_or_else(malformed)?];
        self.read(&mut commands, HEADER as u64)?;
        let mut rest = &commands[..];
        while !rest.is_empty() {
            let (kind, length) = (word(rest, 0), word(rest, 4).filter(|&len| len >= 8));
            let command = length.and_then(|length| rest.split_at_checked(length));
            let (command, after) = command.ok_or_else(malformed)?;
            rest = after;
            let records = command
                .get(SEGMENT..)
                .filter(|_| kind == Some(LC_SEGMENT_64));
            for record in records.unwrap_or_default().as_chunks::<RECORD>().0 {
                let name = record[..16].strip_prefix(SECTION.as_bytes());
                if name.is_some_and(|rest| rest.iter().all(|&byte| byte == 0)) {
                    let mut size = [0; 8];
                    size.copy_from_slice(&record[40..48]);
                    let size = u64::from_le_bytes(size);
                    let at = word(record, 48).ok_or_else(malformed)? as u64;
                    let end = at.checked_add(size).filter(|&end| end <= self.len);
                    return end.map(|_| (at, size)).ok_or_else(malformed);
                }
            }
        }
        Err("the object has no urustc metadata".into())
    }

    /// Where the artifact of a program or library for Windows starts, and its
    /// length. An object's header follows a signature, whose place is in the
    /// file's first bytes.
    fn image_section(&self) -> Result<(u64, u64), String> {
        let mut at = [0; 4];
        self.read(&mut at, 0x3c)?;
        let at = u64::from(u32::from_le_bytes(at));
        let mut signature = [0; 4];
        self.read(&mut signature, at)?;
        match &signature {
            b"PE\0\0" => self.coff_section(at + 4),
            _ => Err("a malformed program for Windows".into()),
        }
    }

    /// Where the artifact of the object whose header is at `header` starts, and
    /// its length. A linked file's sections are padded, and it says how long
    /// they are in memory, too.
    fn coff_section(&self, header: u64) -> Result<(u64, u64), String> {
        const HEADER: u64 = 20;
        const RECORD: usize = 40;
        let malformed = || String::from("a malformed object");
        let mut fields = [0; HEADER as usize];
        self.read(&mut fields, header)?;
        let half = |at: usize| u16::from_le_bytes([fields[at], fields[at + 1]]);
        let mut records = vec![0; RECORD * usize::from(half(2))];
        self.read(&mut records, header + HEADER + u64::from(half(16)))?;
        let mut records = records.as_chunks::<RECORD>().0.iter();
        let found = records.find(|record| {
            let rest = record[..8].strip_prefix(SECTION.as_bytes());
            rest == Some(&[0])
        });
        let found = found.ok_or("the object has no urustc metadata")?;
        let word = |at: usize| {
            u64::from(u32::from_le_bytes([
                found[at],
                found[at + 1],
                found[at + 2],
                found[at + 3],
            ]))
        };
        let (used, stored, at) = (word(8), word(16), word(20));
        let len = if used == 0 { stored } else { used.min(stored) };
        (at + len <= self.len)
            .then_some((at, len))
            .ok_or_else(malformed)
    }

    /// Where the WebAssembly module's artifact starts, and its length. Each
    /// section is its kind, its length and its content, a custom one's (kind
    /// 0) beginning with the length of its name and the name.
    fn custom_section(&self) -> Result<(u64, u64), String> {
        let malformed = || String::from("a malformed WebAssembly module");
        // A kind and two numbers of at most five bytes, and the name.
        const START: usize = 1 + 2 * 5 + SECTION.len();
        let mut at = MODULE.len() as u64;
        while at < self.len {
            let mut start = [0; START];
            let readable = (self.len - at).min(START as u64) as usize;
            self.read(&mut start[..readable], at)?;
            let mut rest = &start[1..readable];
            let length = number(&mut rest).ok_or_else(malformed)?;
            let content = at + (readable - rest.len()) as u64;
            let end = content.checked_add(length).filter(|&end| end <= self.len);
            let end = end.ok_or_else(malformed)?;
            let named = start[0] == 0
                && number(&mut rest) == Some(SECTION.len() as u64)
                && rest.starts_with(SECTION.as_bytes());
            if named {
                let artifact = at + (readable - rest.len() + SECTION.len()) as u64;
                return (artifact <= end)
                    .then(|| (artifact, end - artifact))
                    .ok_or_else(malformed);
            }
            at = end;
        }
        Err("the WebAssembly module has no urustc metadata".into())
    }

    /// The artifact's first bytes, which hold its preamble.
    pub fn first(&self) -> Result<Vec<u8>, String> {
        let mut bytes = vec![0; self.len.min(PREAMBLE_READ) as usize];
        self.read(&mut bytes, 0)?;
        Ok(bytes)
    }

    /// The artifact's bytes.
    pub fn whole(&self) -> Result<Vec<u8>, String> {
        let mut bytes = vec![0; self.len as usize];
        self.read(&mut bytes, 0)?;
        Ok(bytes)
    }

    /// Fills `bytes` from the artifact's offset `at`.
    pub fn read(&self, bytes: &mut [u8], at: u64) -> Result<(), String> {
        read_at(&self.file, bytes, self.base + at).map_err(|error| error.to_string())
    }

    /// Where the archive's artifact starts, and its length.
    fn member(&self) -> Result<(u64, u64), String> {
        let mut at = ARCHIVE.len() as u64;
        let mut header = [0; HEADER];
        while at + HEADER as u64 <= self.len {
            self.read(&mut header, at)?;
            at += HEADER as u64;
            let (name, size) = (text(&header[..16]), text(&header[48..58]));
            let size: u64 = size.parse().map_err(|_| "a malformed library archive")?;
            if at.checked_add(size).is_none_or(|end| end > self.len) {
                return Err("a truncated library archive".into());
            }
            if name.trim_end_matches('/') == MEMBER {
                return Ok((at, size));
            }
            // In an archive for macOS, a member's bytes begin with its name.
            if let Some(length) = name.strip_prefix("#1/") {
                let length: u64 = length.parse().map_err(|_| "a malformed library archive")?;
                let mut long = [0; MEMBER.len() + 1];
                if length > long.len() as u64 && length <= size {
                    self.read(&mut long, at)?;
                    if long.strip_suffix(b"\0") == Some(MEMBER.as_bytes()) {
                        return Ok((at + length, size - length));
                    }
                }
            }
            at += size + size % 2;
        }
        Err("the library archive has no urustc metadata".into())
    }
}

/// Fills `bytes` from offset `at` of `file`.
#[cfg(unix)]
pub fn read_at(file: &File, bytes: &mut [u8], at: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, bytes, at)
}

/// Fills `bytes` from offset `at` of `file`. A host without positioned reads
/// moves the file's one position, which no other read relies on.
#[cfg(not(unix))]
pub fn read_at(mut file: &File, bytes: &mut [u8], at: u64) -> io::Result<()> {
    use std::io::{Read, Seek, SeekFrom};
    file.seek(SeekFrom::Start(at))?;
    file.read_exact(bytes)
}

/// Takes a number of at most 32 bits from the front of `bytes`: seven bits a
/// byte, the lowest first, each byte but the last with its high bit set.
pub fn number(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    for at in 0..5 {
        let byte = *bytes.get(at)?;
        value |= u64::from(byte & 0x7f) << (7 * at);
        if byte & 0x80 == 0 {
            *bytes = &bytes[at + 1..];
            return u32::try_from(value).ok().map(u64::from);
        }
    }
    None
}

/// Appends `value` to `out` as [`number`] reads it.
pub fn write_number(out: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// A header field: text padded with spaces.
fn text(field: &[u8]) -> &str {
    std::str::from_utf8(field).unwrap_or_default().trim_end()
}
