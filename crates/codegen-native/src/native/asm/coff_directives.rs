//! The directives of the assemblers for Windows that others lack or read
//! differently.

use super::{
    allocation_cpp::Error,
    assembly_module_expression_h::{assembly_integer_expression, assembly_module_expression},
    assembly_module_text_h::ModuleCursor,
    lowir_instruction_h::kNoId,
    native_asm_environment_h::EnvironmentError,
    native_asm_module_h::{DataRelocation, ModuleAssembler, SectionTraits},
    object_file_h::{self as object, Binding, SectionKind, SymbolType},
};
use crate::compat::{byte_string::ByteString, vector};

/// The kind of a section without flags. Its name says it.
fn default_kind(name: &[u8]) -> SectionKind {
    let begins = |start: &[u8]| {
        let rest = name.strip_prefix(start);
        rest.is_some_and(|rest| matches!(rest.first(), None | Some(b'$' | b'.')))
    };
    if begins(b".text") {
        SectionKind::Text
    } else if begins(b".bss") {
        SectionKind::Bss
    } else if [&b".rdata"[..], b".rodata", b".pdata", b".xdata"]
        .into_iter()
        .any(begins)
    {
        SectionKind::Rodata
    } else if name.starts_with(b".debug") || begins(b".drectve") {
        SectionKind::Metadata
    } else {
        SectionKind::Data
    }
}

/// The kind of a section with `flags`, if each is one.
fn stated_kind(flags: &[u8]) -> Option<SectionKind> {
    if flags.iter().any(|flag| !b"abdnDrswxyi".contains(flag)) {
        return None;
    }
    let has = |flag| flags.contains(&flag);
    Some(if has(b'x') {
        SectionKind::Text
    } else if has(b'b') {
        SectionKind::Bss
    } else if has(b'n') || has(b'D') || has(b'i') {
        SectionKind::Metadata
    } else if has(b'r') && !has(b'w') {
        SectionKind::Rodata
    } else {
        SectionKind::Data
    })
}

impl ModuleAssembler<'_> {
    /// Handles the directive `name` if it is one of Windows'.
    pub(super) fn coff_directive(
        &mut self,
        name: &[u8],
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<bool, EnvironmentError> {
        match name {
            b".section" | b".pushsection" => {
                if name == b".pushsection" {
                    vector::push(&mut self.section_stack_, self.section_)?;
                }
                self.coff_section(cursor)?;
            }
            // A symbol's class and type stand between these two.
            b".def" if self.described_ == 0 => self.described_ = self.symbol(cursor)?,
            b".endef" if self.described_ != 0 => self.described_ = 0,
            b".scl" if self.described_ != 0 => {
                const EXTERNAL: u64 = 2;
                if assembly_integer_expression(cursor)? == EXTERNAL {
                    self.symbols_
                        .bind(self.out_, self.described_, Binding::Global)?;
                }
            }
            b".def" | b".endef" | b".scl" => {
                let message = b"a symbol is described from .def to .endef";
                return Err(cursor.fail_literal(message).into());
            }
            b".type" if self.described_ != 0 => {
                const FUNCTION: u64 = 2;
                if assembly_integer_expression(cursor)? >> 4 == FUNCTION {
                    self.out_.symbols[self.described_ as usize].r#type = SymbolType::Function;
                }
            }
            b".hidden" | b".local" | b".previous" | b".protected" | b".size" | b".subsection"
            | b".symver" | b".type" => {
                let message =
                    ByteString::concat(b"directive of ELF alone: ", name).map_err(Error::from)?;
                return Err(cursor.fail(&message).into());
            }
            b".rva" => self.places(cursor, object::R_COFF_ADDR32NB)?,
            b".secrel32" => self.places(cursor, object::R_COFF_SECREL)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Writes where symbols are in the image or in their sections, which
    /// relocations of the type `kind` say.
    fn places(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
        kind: object::RelocationType,
    ) -> Result<(), EnvironmentError> {
        loop {
            let value = assembly_module_expression(cursor, self)?;
            let offset = self.offset();
            let zeroed = self.out_.sections[self.section_ as usize].kind.zeroed();
            if value.positive == kNoId || value.negative != kNoId || zeroed {
                return Err(cursor
                    .fail_literal(b"a place is that of a symbol, in a section with contents")
                    .into());
            }
            self.write(&[0; 4])?;
            vector::push(
                &mut self.data_relocations_,
                DataRelocation {
                    offset,
                    anchor: offset,
                    addend: value.bits,
                    section: self.section_,
                    positive: value.positive,
                    negative: kNoId,
                    bytes: 4,
                    absolute_type: kind,
                    expression: kNoId,
                },
            )?;
            if !cursor.take(b',') {
                return Ok(());
            }
        }
    }

    /// Enters the section that a `.section` directive describes: its name,
    /// its flags, and which symbol's section it is of several.
    fn coff_section(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<(), EnvironmentError> {
        let name = cursor.section_name()?;
        if name.is_empty() {
            return Err(cursor
                .fail_literal(b"module section name cannot be empty")
                .into());
        }
        let mut kind = default_kind(name.as_bytes());
        let mut group = None;
        let stated = cursor.take(b',');
        if stated {
            let flags = cursor.quoted()?;
            kind = match stated_kind(flags.as_bytes()) {
                Some(kind) => kind,
                None => {
                    return Err(cursor
                        .fail_literal(b"unknown flag of a section for Windows")
                        .into());
                }
            };
            if cursor.take(b',') {
                // ELF has a section's type here.
                let foreign = cursor.take(b'@') || cursor.take(b'%');
                let rule = cursor.word()?;
                let rules: [&[u8]; 4] = [b"discard", b"one_only", b"same_size", b"same_contents"];
                if foreign || !rules.contains(&rule.as_bytes()) || !cursor.take(b',') {
                    return Err(cursor
                        .fail_literal(
                            b"a section of several has a rule such as `discard`, and a symbol",
                        )
                        .into());
                }
                group = Some(cursor.section_name()?);
            }
        }
        let mut traits = SectionTraits::default();
        if let Some(group) = &group {
            traits.group = group.as_bytes();
        }
        self.section(name.as_bytes(), kind, traits, !stated)?;
        if let Some(group) = &group {
            self.group(group.as_bytes(), false)?;
        }
        Ok(())
    }
}
