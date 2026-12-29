//! The directives of Apple's assembler that others lack or read differently.

use super::{
    allocation_cpp::Error,
    assembly_module_expression_h::assembly_integer_expression,
    assembly_module_text_h::ModuleCursor,
    macho_specifier::{self, Specifier},
    native_asm_environment_h::EnvironmentError,
    native_asm_module_h::{ModuleAssembler, SectionTraits},
    native_asm_module_layout_h::Fragment,
    native_asm_module_symbols_cpp::object_string,
    object_file_h::{self as object, Binding, SectionKind, SymbolType},
};
use crate::compat::byte_string::ByteString;

const BYTE_LIMIT: u64 = 64 * 1024 * 1024;

/// The directives that enter a section, and the alignment that some give it.
const SECTIONS: [(&[u8], &[u8], u64); 16] = [
    (b".const", b"__TEXT,__const", 0),
    (b".static_const", b"__TEXT,__static_const", 0),
    (b".cstring", b"__TEXT,__cstring,cstring_literals", 0),
    (b".literal4", b"__TEXT,__literal4,4byte_literals", 4),
    (b".literal8", b"__TEXT,__literal8,8byte_literals", 8),
    (b".literal16", b"__TEXT,__literal16,16byte_literals", 16),
    (b".constructor", b"__TEXT,__constructor", 0),
    (b".destructor", b"__TEXT,__destructor", 0),
    (b".const_data", b"__DATA,__const", 0),
    (b".static_data", b"__DATA,__static_data", 0),
    (b".dyld", b"__DATA,__dyld", 0),
    (
        b".mod_init_func",
        b"__DATA,__mod_init_func,mod_init_funcs",
        4,
    ),
    (
        b".mod_term_func",
        b"__DATA,__mod_term_func,mod_term_funcs",
        4,
    ),
    (b".tdata", b"__DATA,__thread_data,thread_local_regular", 0),
    (b".tlv", b"__DATA,__thread_vars,thread_local_variables", 0),
    (
        b".thread_init_func",
        b"__DATA,__thread_init,thread_local_init_function_pointers",
        0,
    ),
];

fn rest_of_line(cursor: &mut ModuleCursor<'_>) -> Result<ByteString, Error> {
    let mut text = ByteString::new();
    cursor.space();
    while cursor.current(0) != 0 {
        text.push_back(cursor.current(0))?;
        cursor.advance(1);
    }
    Ok(ByteString::from_bytes(text.as_bytes().trim_ascii_end())?)
}

/// The kind of the object's section for the one that a specifier describes.
fn section_kind(stated: &Specifier<'_>) -> SectionKind {
    const INSTRUCTIONS: u32 = 0x8000_0400;
    if stated.is_zeros() {
        SectionKind::Bss
    } else if stated.flags & INSTRUCTIONS != 0 {
        SectionKind::Text
    } else if stated.segment == b"__TEXT" {
        SectionKind::Rodata
    } else {
        SectionKind::Data
    }
}

impl ModuleAssembler<'_> {
    /// Handles the directive `name` if it is one of Apple's.
    pub(super) fn mach_o_directive(
        &mut self,
        name: &[u8],
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<bool, EnvironmentError> {
        if let Some(&(_, section, align)) = SECTIONS.iter().find(|row| row.0 == name) {
            self.mach_o_section(section, cursor)?;
            let section = &mut self.out_.sections[self.section_ as usize];
            section.align = section.align.max(align);
            if align > 1 {
                self.pad(align)?;
            }
            return Ok(true);
        }
        match name {
            b".section" | b".pushsection" => {
                if name == b".pushsection" {
                    crate::compat::vector::push(&mut self.section_stack_, self.section_)?;
                }
                let text = rest_of_line(cursor)?;
                self.mach_o_section(text.as_bytes(), cursor)?;
            }
            b".zerofill" | b".tbss" => {
                let mut section =
                    ByteString::from_bytes(b"__DATA,__thread_bss").map_err(Error::from)?;
                if name == b".zerofill" {
                    section = cursor.word()?;
                    section.push_back(b',').map_err(Error::from)?;
                    if !cursor.take(b',') {
                        return Err(cursor
                            .fail_literal(b".zerofill requires a segment and a section")
                            .into());
                    }
                    section
                        .append(cursor.word()?.as_bytes())
                        .map_err(Error::from)?;
                }
                let kind: &[u8] = if name == b".tbss" {
                    b",thread_local_zerofill"
                } else {
                    b",zerofill"
                };
                section.append(kind).map_err(Error::from)?;
                if name == b".zerofill" && !cursor.take(b',') {
                    let (current, previous) = (self.section_, self.previous_);
                    self.mach_o_section(section.as_bytes(), cursor)?;
                    (self.section_, self.previous_) = (current, previous);
                } else {
                    self.zeroed_symbol(section.as_bytes(), cursor)?;
                }
            }
            b".lcomm" => self.zeroed_symbol(b"__DATA,__bss,zerofill", cursor)?,
            b".comm" => {
                let id = self.symbols_.token(self.out_, cursor)?;
                let (size, align) = zeroed_size(cursor)?;
                self.symbols_.bind(self.out_, id, Binding::Global)?;
                self.symbols_
                    .define(self.out_, id, object::kCommonSection, align)?;
                let symbol = &mut self.out_.symbols[id as usize];
                (symbol.r#type, symbol.size) = (SymbolType::Object, size);
            }
            b".no_dead_strip"
            | b".alt_entry"
            | b".reference"
            | b".lazy_reference"
            | b".weak_reference"
            | b".weak_def_can_be_hidden" => loop {
                let id = self.symbols_.token(self.out_, cursor)?;
                match name {
                    b".no_dead_strip" => self.out_.symbols[id as usize].retain = true,
                    b".alt_entry" => self.out_.symbols[id as usize].alternate_entry = true,
                    b".weak_reference" | b".weak_def_can_be_hidden" => {
                        self.symbols_.bind(self.out_, id, Binding::Weak)?;
                    }
                    _ => {}
                }
                if !cursor.take(b',') {
                    break;
                }
            },
            // Nothing in the object depends on these: the version of the system
            // is that of the compiler's option.
            b".data_region"
            | b".end_data_region"
            | b".build_version"
            | b".macosx_version_min"
            | b".ios_version_min"
            | b".addrsig"
            | b".addrsig_sym"
            | b".cg_profile"
            | b".desc"
            | b".file"
            | b".ident" => {
                rest_of_line(cursor)?;
            }
            b".hidden" | b".local" | b".rodata" | b".size" | b".subsection" | b".type"
            | b".weak" => {
                let message =
                    ByteString::concat(b"directive of ELF alone: ", name).map_err(Error::from)?;
                return Err(cursor.fail(&message).into());
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Enters the section that `text` describes.
    fn mach_o_section(
        &mut self,
        text: &[u8],
        cursor: &ModuleCursor<'_>,
    ) -> Result<(), EnvironmentError> {
        let wrong = |problem: &[u8]| -> Result<EnvironmentError, Error> {
            let mut message = ByteString::concat(b"invalid Mach-O section specifier: ", problem)?;
            message.append(b": ")?;
            message.append(text)?;
            Ok(cursor.fail(&message).into())
        };
        let stated = match macho_specifier::read(text) {
            Ok(stated) => stated,
            Err(problem) => return Err(wrong(problem)?),
        };
        let standard: Option<(&[u8], SectionKind)> = match (stated.segment, stated.section) {
            (b"__TEXT", b"__text") => Some((b".text", SectionKind::Text)),
            (b"__TEXT", b"__const") => Some((b".rodata", SectionKind::Rodata)),
            (b"__DATA", b"__data") => Some((b".data", SectionKind::Data)),
            (b"__DATA", b"__bss") => Some((b".bss", SectionKind::Bss)),
            _ => None,
        };
        if let Some((name, kind)) = standard {
            return self.section(name, kind, SectionTraits::default(), false);
        }
        // A section is stated in full once, and then often by its name alone.
        for section in self.out_.sections.iter().skip(1) {
            let name = object_string(self.out_, section.name);
            let Ok(known) = macho_specifier::read(name) else {
                continue;
            };
            if (known.segment, known.section) != (stated.segment, stated.section) {
                continue;
            }
            if stated.typed && (known.flags ^ stated.flags) & 0xff != 0 {
                return Err(wrong(b"another type than the section has already")?);
            }
            let (name, kind) = (
                ByteString::from_bytes(name).map_err(Error::from)?,
                section.kind,
            );
            return self.section(name.as_bytes(), kind, SectionTraits::default(), false);
        }
        self.section(text, section_kind(&stated), SectionTraits::default(), false)
    }

    /// Fills the section up to a multiple of `align`.
    fn pad(&mut self, align: u64) -> Result<(), EnvironmentError> {
        if self.layout_.pending(self.section_) {
            return Ok(self.stage(Fragment::align(self.offset(), 0, align, u64::MAX))?);
        }
        let section = &mut self.out_.sections[self.section_ as usize];
        let padding = section.size.wrapping_neg() & (align - 1);
        Ok(Self::reserve(section, padding, 0)?)
    }

    /// Defines a symbol with zeroed storage in a section, not entering it.
    fn zeroed_symbol(
        &mut self,
        section: &[u8],
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<(), EnvironmentError> {
        let id = self.symbols_.token(self.out_, cursor)?;
        let (size, align) = zeroed_size(cursor)?;
        let (current, previous) = (self.section_, self.previous_);
        self.mach_o_section(section, cursor)?;
        let storage = &mut self.out_.sections[self.section_ as usize];
        storage.align = storage.align.max(align);
        self.pad(align)?;
        let offset = self.offset();
        self.symbols_.define(self.out_, id, self.section_, offset)?;
        Self::reserve(&mut self.out_.sections[self.section_ as usize], size, 0)?;
        (self.section_, self.previous_) = (current, previous);
        Ok(())
    }
}

/// The size of zeroed storage, and its alignment, which is given as a power.
fn zeroed_size(cursor: &mut ModuleCursor<'_>) -> Result<(u64, u64), EnvironmentError> {
    if !cursor.take(b',') {
        return Err(cursor
            .fail_literal(b"zeroed storage requires a size")
            .into());
    }
    let size = assembly_integer_expression(cursor)?;
    let power = if cursor.take(b',') {
        assembly_integer_expression(cursor)?
    } else {
        0
    };
    if size > BYTE_LIMIT || power > 15 {
        return Err(cursor
            .fail_literal(b"zeroed storage requires a bounded size and an alignment below 2^16")
            .into());
    }
    Ok((size, 1 << power))
}
