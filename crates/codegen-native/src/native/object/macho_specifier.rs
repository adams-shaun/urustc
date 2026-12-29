//! The name that a program gives a section of a Mach-O object, as Apple's
//! assembler takes it: `segment,section[,type[,attributes[,stub size]]]`,
//! where the attributes have `+` between them.

/// The most bytes of a segment's or section's name.
const NAME: usize = 16;
/// The type of a section whose data are only zeros, which are not written.
pub const ZEROFILL: u32 = 1;
const SYMBOL_STUBS: u32 = 8;

/// The types by their number.
const TYPES: [&[u8]; 22] = [
    b"regular",
    b"zerofill",
    b"cstring_literals",
    b"4byte_literals",
    b"8byte_literals",
    b"literal_pointers",
    b"non_lazy_symbol_pointers",
    b"lazy_symbol_pointers",
    b"symbol_stubs",
    b"mod_init_funcs",
    b"mod_term_funcs",
    b"coalesced",
    b"",
    b"interposing",
    b"16byte_literals",
    b"",
    b"",
    b"thread_local_regular",
    b"thread_local_zerofill",
    b"thread_local_variables",
    b"thread_local_variable_pointers",
    b"thread_local_init_function_pointers",
];

const ATTRIBUTES: [(&[u8], u32); 8] = [
    (b"none", 0),
    (b"pure_instructions", 0x8000_0000),
    (b"no_toc", 0x4000_0000),
    (b"strip_static_syms", 0x2000_0000),
    (b"no_dead_strip", 0x1000_0000),
    (b"live_support", 0x0800_0000),
    (b"self_modifying_code", 0x0400_0000),
    (b"debug", 0x0200_0000),
];

/// The sections that have a type or attributes of their own if their name
/// alone is given.
const KNOWN: [(&[u8], &[u8], u32); 16] = [
    (b"__TEXT", b"__text", 0x8000_0000),
    (b"__TEXT", b"__cstring", 2),
    (b"__TEXT", b"__literal4", 3),
    (b"__TEXT", b"__literal8", 4),
    (b"__TEXT", b"__literal16", 0x0e),
    (b"__TEXT", b"__eh_frame", 0x6800_000b),
    (b"__DATA", b"__nl_symbol_ptr", 6),
    (b"__DATA", b"__la_symbol_ptr", 7),
    (b"__DATA", b"__mod_init_func", 9),
    (b"__DATA", b"__mod_term_func", 0x0a),
    (b"__DATA", b"__bss", ZEROFILL),
    (b"__DATA", b"__common", ZEROFILL),
    (b"__DATA", b"__thread_data", 0x11),
    (b"__DATA", b"__thread_bss", 0x12),
    (b"__DATA", b"__thread_vars", 0x13),
    (b"__DATA", b"__thread_init", 0x15),
];

/// What a section's name states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specifier<'s> {
    pub segment: &'s [u8],
    pub section: &'s [u8],
    /// The type and the attributes, as the section's header has them.
    pub flags: u32,
    /// Whether the name tells the type, so that it is not that of the other
    /// data in the section.
    pub typed: bool,
    pub stub_size: u32,
}

impl Specifier<'_> {
    /// Whether the section has only zeros, whose number alone is written.
    pub fn is_zeros(&self) -> bool {
        matches!(self.flags & 0xff, ZEROFILL | 0x12)
    }
}

/// Reads `text`, or says what is wrong with it.
pub fn read(text: &[u8]) -> Result<Specifier<'_>, &'static [u8]> {
    let mut parts = text.splitn(5, |&byte| byte == b',').map(<[u8]>::trim_ascii);
    let mut part = || parts.next().unwrap_or_default();
    let (segment, section) = (part(), part());
    if !(1..=NAME).contains(&segment.len()) || !(1..=NAME).contains(&section.len()) {
        return Err(b"a segment and a section need names of 1 to 16 characters");
    }
    let (kind, attributes, stub_size) = (part(), part(), part());
    if kind.is_empty() {
        let known = KNOWN
            .iter()
            .find(|row| (row.0, row.1) == (segment, section));
        return Ok(Specifier {
            segment,
            section,
            flags: known.map_or(0, |row| row.2),
            typed: false,
            stub_size: 0,
        });
    }
    let kind = TYPES.iter().position(|&name| name == kind);
    let mut flags = kind.ok_or(&b"unknown section type"[..])? as u32;
    for name in attributes.split(|&byte| byte == b'+') {
        let name = name.trim_ascii();
        let known = ATTRIBUTES.iter().find(|row| row.0 == name);
        flags |= match known {
            None if name.is_empty() => 0,
            None => return Err(b"unknown section attribute"),
            Some(row) => row.1,
        };
    }
    let stubs = flags & 0xff == SYMBOL_STUBS;
    let stub_size = match (stubs, stub_size.is_empty()) {
        (false, true) => 0,
        (true, true) => return Err(b"a section of type symbol_stubs needs the size of a stub"),
        (false, false) => return Err(b"only a section of type symbol_stubs has a stub size"),
        (true, false) => (std::str::from_utf8(stub_size).ok())
            .and_then(|digits| digits.parse().ok())
            .ok_or(&b"malformed stub size"[..])?,
    };
    Ok(Specifier {
        segment,
        section,
        flags,
        typed: true,
        stub_size,
    })
}

#[cfg(test)]
mod tests {
    use super::{Specifier, read};

    fn flags(text: &str) -> Result<u32, &'static [u8]> {
        read(text.as_bytes()).map(|found| found.flags)
    }

    #[test]
    fn parts_and_their_defaults() {
        let expected = Specifier {
            segment: b"__DATA",
            section: b"__stubs",
            flags: 0x8000_0008,
            typed: true,
            stub_size: 16,
        };
        let text = b" __DATA , __stubs,symbol_stubs,pure_instructions, 16";
        assert_eq!(read(text), Ok(expected));
        assert_eq!(flags("__DATA,__mine"), Ok(0));
        assert_eq!(flags("__DATA,__mod_init_func"), Ok(9));
        assert_eq!(flags("__DATA,__mod_init_func,regular"), Ok(0));
        assert_eq!(flags("__DATA_CONST,__mod_init_func"), Ok(0));
        assert_eq!(flags("__DATA,__a,mod_init_funcs"), Ok(9));
        let several = "__TEXT,__a,regular,none+no_dead_strip+live_support";
        assert_eq!(flags(several), Ok(0x1800_0000));
        assert_eq!(flags("__TEXT,__a,,no_dead_strip"), Ok(0));
    }

    #[test]
    fn malformed_names() {
        for wrong in [
            "",
            "__DATA",
            "__DATA,",
            ",__a",
            "__DATA,seventeen_letters",
            "__DATA,__a,wrong",
            "__DATA,__a,regular,wrong",
            "__DATA,__a,regular,none,16",
            "__DATA,__a,symbol_stubs",
            "__DATA,__a,symbol_stubs,none,x",
        ] {
            assert!(read(wrong.as_bytes()).is_err(), "{wrong}");
        }
    }
}
