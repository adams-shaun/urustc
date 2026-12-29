use super::elf_object_writer_cpp::mark_referenced_symbols;
use super::lowir_startup_sections_h::{finalizer_section, initializer_section};
use super::macho_encoder_h::{Address, Encoder, Placement, Section, Symbol, align_up};
use super::macho_specifier;
use super::object_file_h::{self as object, *};
use crate::compat::{
    byte_string::{ByteString, StringError},
    sort, vector,
};

/// The attribute of a section with functions.
const SOME_INSTRUCTIONS: u32 = 0x400;
/// The type of a section with the descriptions of a thread's variables.
const THREAD_VARIABLES: u32 = 0x13;

impl Encoder<'_> {
    pub(super) fn fail(&mut self, message: &[u8]) -> Result<bool, StringError> {
        self.error_
            .move_assign(crate::compat::cpp_try!(ByteString::concat(
                b"Mach-O: ",
                message,
            )));
        Ok(false)
    }
    /// Refuses the name `spelling` that the program gives a section.
    fn wrong_section(&mut self, problem: &[u8], spelling: &[u8]) -> Result<bool, StringError> {
        let mut message = crate::compat::cpp_try!(ByteString::concat(problem, b": "));
        crate::compat::cpp_try!(message.append(spelling));
        self.fail(message.as_bytes())
    }
    pub(super) fn section(
        &mut self,
        segment: &[u8],
        name: &ByteString,
        flags: u32,
    ) -> Result<u32, StringError> {
        for (i, section) in self.sections_.iter().enumerate() {
            if section.segment.as_bytes() == segment
                && section.name.as_bytes() == name.as_bytes()
                && section.flags == flags
            {
                return Ok(i as u32);
            }
        }
        let mut entry = Section::default();
        crate::compat::cpp_try!(entry.segment.assign(segment));
        crate::compat::cpp_try!(entry.name.assign(name.as_bytes()));
        entry.flags = flags;
        crate::compat::cpp_try!(vector::push(&mut self.sections_, entry));
        Ok(self.sections_.len().wrapping_sub(1) as u32)
    }
    pub(super) fn sections(&mut self) -> Result<bool, StringError> {
        crate::compat::cpp_try!(vector::resize(
            &mut self.placements_,
            self.input_.sections.len(),
            Placement::default(),
        ));
        let mut weak_data = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut weak_data,
            self.input_.sections.len(),
            0u8,
        ));
        for symbol in &self.input_.symbols {
            if symbol.binding == Binding::Weak
                && (symbol.section as usize) < self.input_.sections.len()
                && self.input_.sections[symbol.section as usize].kind == SectionKind::Bss
            {
                weak_data[symbol.section as usize] = 1;
            }
        }
        let append = |this: &mut Self, s: usize| -> Result<bool, StringError> {
            let source = &this.input_.sections[s];
            let tail = &this.input_.strings[source.name as usize..];
            let spelling = crate::compat::cpp_try!(ByteString::from_bytes(
                &tail[..tail.iter().position(|&b| b == 0).expect("C string")],
            ));
            let spelling = spelling.as_bytes();
            let mut segment: &[u8] = b"__DATA";
            let mut name = ByteString::new();
            let mut flags = 0;
            let mut stub_size = 0;
            match source.kind {
                SectionKind::Text => {
                    segment = b"__TEXT";
                    crate::compat::cpp_try!(name.assign(b"__text"));
                    flags = 0x80000400;
                }
                SectionKind::Rodata => {
                    segment = b"__TEXT";
                    crate::compat::cpp_try!(name.assign(if spelling == b".eh_frame" {
                        b"__eh_frame"
                    } else if spelling == b".gcc_except_table" {
                        b"__gcc_except_tab"
                    } else {
                        b"__const"
                    }));
                    if spelling == b".eh_frame" {
                        flags = 0x6800000b;
                    }
                }
                SectionKind::Bss => {
                    crate::compat::cpp_try!(name.assign(if weak_data[s] != 0 {
                        b"__data"
                    } else {
                        b"__bss"
                    }));
                    flags = if weak_data[s] != 0 { 0 } else { 1 };
                }
                SectionKind::TlsData => {
                    crate::compat::cpp_try!(name.assign(b"__thread_data"));
                    flags = 0x11;
                }
                SectionKind::TlsBss => {
                    crate::compat::cpp_try!(name.assign(b"__thread_bss"));
                    flags = 0x12;
                }
                SectionKind::InitArray => {
                    crate::compat::cpp_try!(name.assign(b"__mod_init_func"));
                    flags = 9;
                }
                SectionKind::FiniArray => {
                    crate::compat::cpp_try!(name.assign(b"__mod_term_func"));
                    flags = 10;
                }
                SectionKind::Metadata | SectionKind::MetadataStrings => {
                    segment = b"__DWARF";
                    if spelling.is_empty() {
                        crate::compat::cpp_try!(name.assign(b"__metadata"));
                    } else {
                        let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(
                            &spelling[usize::from(spelling[0] == b'.')..],
                        ));
                        crate::compat::cpp_try!(suffix.insert_prefix(b"__"));
                        name.move_assign(suffix);
                    }
                    flags = 0x02000000;
                }
                _ => {
                    crate::compat::cpp_try!(name.assign(
                        if spelling.starts_with(b".data.rel.ro") {
                            b"__const"
                        } else {
                            b"__data"
                        },
                    ));
                }
            }
            let standard = spelling.starts_with(b".text")
                || spelling.starts_with(b".data")
                || spelling.starts_with(b".rodata")
                || spelling.starts_with(b".bss")
                || spelling.starts_with(b".tdata")
                || spelling.starts_with(b".tbss")
                || source.kind == SectionKind::InitArray
                || source.kind == SectionKind::FiniArray
                || spelling == b".eh_frame"
                || spelling == b".gcc_except_table"
                || spelling.starts_with(b".debug_");
            if !standard && !spelling.is_empty() {
                if spelling.contains(&b',') {
                    let stated = match macho_specifier::read(spelling) {
                        Ok(stated) => stated,
                        Err(problem) => return this.wrong_section(problem, spelling),
                    };
                    segment = stated.segment;
                    crate::compat::cpp_try!(name.assign(stated.section));
                    flags = stated.flags;
                    stub_size = stated.stub_size;
                    if source.kind == SectionKind::Text {
                        flags |= SOME_INSTRUCTIONS;
                    }
                    // Functions and data may be in one section.
                    let known = this.sections_.iter_mut().find(|known| {
                        known.segment.as_bytes() == segment
                            && known.name.as_bytes() == stated.section
                    });
                    if let Some(known) = known {
                        if stated.typed && (known.flags ^ flags) & 0xff != 0 {
                            let problem = b"another type than the section has already";
                            return this.wrong_section(problem, spelling);
                        }
                        let kind = known.flags & 0xff;
                        let both = kind | (known.flags | flags) & !0xff;
                        known.flags = both;
                        flags = both;
                    }
                    if stated.is_zeros() && source.bytes.iter().any(|&byte| byte != 0) {
                        return this.wrong_section(b"a section of zeros has other data", spelling);
                    }
                } else {
                    crate::compat::cpp_try!(name.assign(spelling));
                }
            }
            if name.len() > 16
                || source.align == 0
                || (source.align & source.align.wrapping_sub(1)) != 0
                || source.align > (1 << 24)
            {
                return this.fail(
                    crate::compat::cpp_try!(ByteString::concat(
                        b"invalid section name or alignment: ",
                        spelling,
                    ))
                    .as_bytes(),
                );
            }
            let index = crate::compat::cpp_try!(this.section(segment, &name, flags)) as usize;
            let output = &mut this.sections_[index];
            output.stub_size = stub_size;
            let base = align_up(output.size, source.align);
            this.placements_[s] = Placement {
                section: index as u32,
                base,
            };
            output.align = output.align.max(source.align);
            output.size = base.wrapping_add(source.size);
            if weak_data[s] != 0 {
                crate::compat::cpp_try!(vector::resize(
                    &mut output.bytes,
                    base.wrapping_add(source.size) as usize,
                    0,
                ));
            } else if !matches!(flags & 0xff, macho_specifier::ZEROFILL | 0x12) {
                if source.bytes.len() as u64 != source.size {
                    return this.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"section size disagrees with its bytes",
                        ))
                        .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(vector::resize(&mut output.bytes, base as usize, 0,));
                crate::compat::cpp_try!(vector::insert_copy(&mut output.bytes, &source.bytes,));
            }
            Ok(true)
        };
        let mut lifetime_sections = Vec::new();
        for s in 1..self.input_.sections.len() {
            let source = &self.input_.sections[s];
            if source.kind != SectionKind::InitArray && source.kind != SectionKind::FiniArray {
                if !crate::compat::cpp_try!(append(self, s)) {
                    return Ok(false);
                }
                continue;
            }
            let name =
                std::ffi::CStr::from_bytes_until_nul(&self.input_.strings[source.name as usize..])
                    .expect("C string");
            let mut priority = 0;
            let numbered = if source.kind == SectionKind::InitArray {
                initializer_section(name, &mut priority)
            } else {
                finalizer_section(name, &mut priority)
            };
            crate::compat::cpp_try!(vector::push(
                &mut lifetime_sections,
                (if numbered { priority } else { 65535 }, s as u32),
            ));
        }
        sort::sort(&mut lifetime_sections, |a, b| a < b);
        for &(_, s) in &lifetime_sections {
            if !crate::compat::cpp_try!(append(self, s as usize)) {
                return Ok(false);
            }
        }
        Ok(self.sections_.len() <= 255
            || crate::compat::cpp_try!(
                self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"more than 255 sections",))
                        .as_bytes(),
                )
            ))
    }
    pub(super) fn symbol(
        &mut self,
        name: &ByteString,
        r#type: u8,
        section: u8,
        desc: u16,
        value: u64,
    ) -> Result<u32, StringError> {
        let symbol = Symbol {
            name: crate::compat::cpp_try!(ByteString::from_bytes(name.as_bytes())),
            r#type,
            section,
            desc,
            value,
            string: 0,
        };
        crate::compat::cpp_try!(vector::push(&mut self.symbols_, symbol));
        let index = self.symbols_.len().wrapping_sub(1) as u32;
        if section != 0 {
            crate::compat::cpp_try!(self.address_symbols_.insert(
                Address {
                    section: section as u32 - 1,
                    offset: value,
                },
                index,
                false,
            ));
        }
        Ok(index)
    }
    pub(super) fn tlv(
        &mut self,
        original: u32,
        source: &object::Symbol,
        target: &mut Symbol,
    ) -> Result<(), StringError> {
        if !self.has_tlv_ {
            self.has_tlv_ = true;
            self.tlv_section_ = crate::compat::cpp_try!(self.section(
                b"__DATA",
                &crate::compat::cpp_try!(ByteString::from_bytes(b"__thread_vars")),
                THREAD_VARIABLES,
            ));
            let variables = &mut self.sections_[self.tlv_section_ as usize];
            variables.align = variables.align.max(8);
            self.bootstrap_ = crate::compat::cpp_try!(self.symbol(
                &crate::compat::cpp_try!(ByteString::from_bytes(b"__tlv_bootstrap")),
                1,
                0,
                0,
                0,
            ));
        }
        let storage = crate::compat::cpp_try!(self.symbol(
            &crate::compat::cpp_try!(ByteString::concat(
                    b"lcppgm_tlv_",
                    crate::compat::cpp_try!(crate::compat::decimal::unsigned(original as u64,))
                        .as_bytes(),
                )),
            0x0e,
            target.section,
            0,
            target.value,
        ));
        let variables = &mut self.sections_[self.tlv_section_ as usize];
        let at = align_up(variables.bytes.len() as u64, 8) as u32;
        crate::compat::cpp_try!(vector::resize(
            &mut variables.bytes,
            at.wrapping_add(24) as usize,
            0,
        ));
        variables.size = variables.bytes.len() as u64;
        crate::compat::cpp_try!(self.fixup(
            (self.tlv_section_, at),
            self.bootstrap_,
            0,
            8,
            false,
            true,
        ));
        crate::compat::cpp_try!(self.fixup(
            (self.tlv_section_, at.wrapping_add(16)),
            storage,
            0,
            8,
            false,
            true,
        ));
        target.section = self.tlv_section_.wrapping_add(1) as u8;
        target.value = at as u64;
        let _ = source;
        Ok(())
    }
    pub(super) fn symbols(&mut self) -> Result<bool, StringError> {
        crate::compat::cpp_try!(vector::resize(
            &mut self.symbol_index_,
            self.input_.symbols.len(),
            0,
        ));
        crate::compat::cpp_try!(self.symbol(
            &crate::compat::cpp_try!(ByteString::from_bytes(b"Lcppgm_absolute_zero")),
            2,
            0,
            0,
            0,
        ));
        let mut referenced = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut referenced,
            self.input_.symbols.len(),
            0u8,
        ));
        mark_referenced_symbols(self.input_, &mut referenced);
        for i in 1..self.input_.symbols.len() {
            let source = &self.input_.symbols[i];
            if source.r#type == SymbolType::File {
                continue;
            }
            let defined = source.section != kUndefinedSection;
            // The linker looks for each name that is undefined here, used or
            // not. And resolved assembler labels can add extra unwind entries.
            let label = source.alternate_entry && source.binding == Binding::Local;
            if referenced[i] == 0 && (label || !defined) {
                continue;
            }
            let external = source.binding != Binding::Local;
            let section_symbol = source.r#type == SymbolType::Section;
            let name = if section_symbol {
                crate::compat::cpp_try!(ByteString::concat(
                    b"lcppgm_section_",
                    crate::compat::cpp_try!(crate::compat::decimal::unsigned(i as u64)).as_bytes(),
                ))
            } else if source.name == 0 {
                crate::compat::cpp_try!(ByteString::concat(
                    b"lcppgm_anonymous_",
                    crate::compat::cpp_try!(crate::compat::decimal::unsigned(i as u64)).as_bytes(),
                ))
            } else {
                let tail = &self.input_.strings[source.name as usize..];
                if tail[0] == 1 {
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        &tail[1..tail.iter().position(|&b| b == 0).expect("C string")],
                    ))
                } else {
                    crate::compat::cpp_try!(ByteString::concat(
                        b"_",
                        &tail[..tail.iter().position(|&b| b == 0).expect("C string")],
                    ))
                }
            };
            let mut target = Symbol {
                name,
                r#type: u8::from(external),
                section: 0,
                desc: if source.binding == Binding::Weak {
                    if defined { 0x80 } else { 0x40 }
                } else {
                    0
                },
                value: source.value,
                string: 0,
            };
            if source.visibility == Visibility::Hidden || source.visibility == Visibility::Internal
            {
                target.r#type |= 0x10;
            }
            if source.section == kAbsoluteSection {
                target.r#type |= 2;
            } else if source.section == kCommonSection {
                target.value = source.size;
                let mut alignment = 0;
                while (1u64 << alignment) < source.value && alignment < 16 {
                    alignment += 1;
                }
                if alignment > 15 {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"common symbol alignment exceeds Mach-O's limit",
                        ))
                        .as_bytes(),
                    );
                }
                target.desc |= (alignment << 8) as u16;
            } else if defined {
                if source.section as usize >= self.placements_.len() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(b"invalid symbol section",))
                            .as_bytes(),
                    );
                }
                let placement = self.placements_[source.section as usize];
                target.r#type |= 0x0e;
                if source.alternate_entry && source.value != 0 {
                    target.desc |= 0x0200; // N_ALT_ENTRY
                }
                if source.retain {
                    target.desc |= 0x0020; // N_NO_DEAD_STRIP
                }
                target.section = placement.section.wrapping_add(1) as u8;
                target.value = target.value.wrapping_add(placement.base);
                // Assembly may write the description of the variable itself.
                let described =
                    self.sections_[placement.section as usize].flags & 0xff == THREAD_VARIABLES;
                if source.r#type == SymbolType::Tls && !described {
                    crate::compat::cpp_try!(self.tlv(i as u32, source, &mut target));
                }
            }
            self.symbol_index_[i] = crate::compat::cpp_try!(self.symbol(
                &target.name,
                target.r#type,
                target.section,
                target.desc,
                target.value,
            ));
            if source.r#type == SymbolType::Function && target.section != 0 {
                crate::compat::cpp_try!(self.address_symbols_.insert(
                    Address {
                        section: target.section as u32 - 1,
                        offset: target.value,
                    },
                    self.symbol_index_[i],
                    true,
                ));
            }
        }
        Ok(self.sections_.len() <= 255
            || crate::compat::cpp_try!(
                self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"more than 255 sections",))
                        .as_bytes(),
                )
            ))
    }
}
