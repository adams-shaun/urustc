//! Selecting and encoding the functions of one program on several threads.
//!
//! Selection and x86-64 machine-code emission both read only the program and
//! its options, so functions can be selected and encoded side by side into
//! isolated single-function mini images. Splicing into the crate's image and
//! recording unwind/debug metadata stay on the compiling thread in program
//! order, so the object is bit-for-bit identical whatever the thread count.

use super::*;
use crate::code_location_h::CodeLocation;
use crate::compat::threads::Threads;
use crate::emitter_h::EmitStats;
use crate::image_h::MiniOutput;
use crate::in_order::in_order_weighted;

/// What selection takes from the options, from which each thread makes its
/// own selector.
#[derive(Clone, Copy)]
pub(super) struct Selection {
    pub target: Target,
    pub eh_model: EhModel,
    pub position_independent: bool,
    pub optimization_level: i32,
    pub code_options: X86CodeOptions,
}

impl Selection {
    pub fn selector(&self) -> Result<Selector, BadAlloc> {
        let mut selector = crate::compat::cpp_try!(Selector::create());
        let options = &self.code_options;
        let i386 = target_model_h::is_i386(self.target);
        selector.set_target(self.target);
        if i386 {
            selector.set_i386_abi(options.regparm, options.stack_alignment, options.code16gcc);
        }
        selector.set_eh_model(self.eh_model);
        selector.set_position_independent(self.position_independent);
        selector.set_optimization_level(self.optimization_level);
        selector.set_sse2(options.sse2 && !i386);
        selector.set_jump_tables(options.jump_tables && !i386);
        selector.set_kernel_model(options.kernel_model);
        selector.set_loaded(options.loaded && !i386);
        selector.set_got_calls(options.got_calls && !i386);
        Ok(selector)
    }
}

/// Configuration for per-worker x86-64 emission.
#[derive(Clone, Copy)]
struct WorkerEmitConfig {
    target: Target,
    eh_model: EhModel,
    red_zone: bool,
    emit_options: X86CodeOptions,
    runtime: RuntimeSymbols,
    parallel_encode: bool,
}

struct WorkerState {
    selector: Option<Selector>,
    emitter: FunctionEmitter,
    mini: Image,
    emitter_ready: bool,
}

impl WorkerState {
    fn new() -> Self {
        Self {
            selector: None,
            emitter: FunctionEmitter::new(),
            mini: Image::new(),
            emitter_ready: false,
        }
    }
}

/// The instructions that keep one thread busy much longer than it takes to
/// start, some ten milliseconds.
const THREAD_LOAD: usize = 1024;

/// A function to compile.
struct Pending {
    symbol: u32,
    extra_preserved: u32,
    /// The entry that stands in for its body.
    thunk: Option<(JumpThunk, bool)>,
    /// Whether cold-block splitting is allowed for this function.
    split_cold: bool,
}

/// A function's machine code, once `done` (and optionally pre-encoded).
#[derive(Default)]
struct Selected {
    done: bool,
    encoded: bool,
    mir: Function,
    mini: MiniOutput,
    unwind: UnwindFacts,
    cold_unwind: UnwindFacts,
    locations: Vec<CodeLocation>,
    calls_out: bool,
    omit_fp: bool,
    save_shift: i32,
    hot_local_sym: u32,
    cold_sym: u32,
    cold_start: u64,
    cold_end: u64,
    emit_stats: EmitStats,
}

impl ObjectCompiler<'_> {
    /// Whether cold-block splitting and `.rodata` jump tables are permitted for `symbol`.
    pub(super) fn can_split_cold(&self, p: &Program, symbol: u32) -> bool {
        self.cold_sections_
            && !target_model_h::is_i386(self.image_.target)
            && !self.kernel_model_
            && !self.assembly_text_
            && !self.comdat_definition(p, symbol)
            && p.symbols[symbol as usize].metadata.section == 0
    }

    pub(super) fn place_rodata_tables(&mut self, out: &mut ObjectFile) -> Result<(), Error> {
        let count = self.image_.rodata_tables().len();
        if count == 0 {
            return Ok(());
        }
        let mut last_owner = kNoId;
        let mut current_sec = 0u32;
        for i in 0..count {
            let table = self.image_.rodata_tables()[i];
            if (table.owner as usize) < self.pruned_.len()
                && self.pruned_[table.owner as usize] != 0
            {
                continue;
            }
            let sec_idx = if self.function_sections_ {
                if table.owner != last_owner || current_sec == 0 {
                    last_owner = table.owner;
                    current_sec = Self::separate_section(
                        out,
                        c".rodata",
                        SectionKind::Rodata,
                        &mut self.section_names_[SectionKind::Rodata as usize],
                    )?;
                }
                current_sec
            } else {
                self.shared_section(out, c".rodata", SectionKind::Rodata)?
            };
            let section = &mut out.sections[sec_idx as usize];
            section.align = section.align.max(4);
            let offset = align_up(section.size, 4);
            let end = offset.wrapping_add(u64::from(table.count) * 4);
            vector::resize(&mut section.bytes, end as usize, 0)?;
            section.size = end;
            let slot = self.slot(table.symbol);
            self.placement_[slot as usize] = Placement {
                section: sec_idx,
                offset,
                size: 0,
            };
        }
        Ok(())
    }

    pub(super) fn add_rodata_table_relocations(
        &mut self,
        p: &Program,
        out: &mut ObjectFile,
    ) -> Result<(), Error> {
        let table_count = self.image_.rodata_tables().len();
        for i in 0..table_count {
            let table = self.image_.rodata_tables()[i];
            if (table.owner as usize) < self.pruned_.len()
                && self.pruned_[table.owner as usize] != 0
            {
                continue;
            }
            let place = self.placement_[self.slot(table.symbol) as usize];
            for k in 0..table.count {
                let fixup =
                    self.image_.rodata_pc32_fixups()[table.first_fixup.wrapping_add(k) as usize];
                let symbol = self.object_symbol(p, out, fixup.target)?;
                vector::push(
                    &mut out.sections[place.section as usize].relocations,
                    object::Relocation {
                        offset: place.offset.wrapping_add(fixup.rodata_offset),
                        r#type: object::R_X86_64_PC32,
                        symbol,
                        addend: fixup.addend,
                    },
                )?;
            }
        }
        Ok(())
    }

    /// Rewrites a function for its target just before selection. Only this
    /// step of a function's compilation changes the program.
    pub(super) fn legalize(&mut self, program: &mut Program, symbol: u32) -> Result<(), Error> {
        if target_model_h::is_i386(self.image_.target) {
            crate::compat::cpp_try!(legalize_i386_word_pairs(program, symbol));
            crate::compat::cpp_try!(self.check_i386_function(program, symbol));
        }
        if self.library_copies_ {
            crate::compat::cpp_try!(call_library_for_long_copies(
                program,
                symbol,
                kLibraryCopyBytes,
                u64::MAX,
            ));
        }
        Ok(())
    }

    /// The registers this function preserves beyond its convention's.
    pub(super) fn extra_preserved(&self, p: &Program, symbol: u32) -> u32 {
        if self.image_.target == Target::MacOS
            && self.eh_model_ == EhModel::Host
            && p.symbols[symbol as usize].metadata.tls_for != kNoId
        {
            kCallerSavedGprs & !((1u32 << RAX) | (1u32 << RDI))
        } else {
            0
        }
    }

    /// Emits every remaining function if there are threads and work for
    /// more than one; otherwise leaves them to the caller.
    pub(super) fn emit_side_by_side(&mut self, program: &mut Program) -> Result<(), Error> {
        let threads = self.selection_.code_options.threads;
        // The statistics count and time one selector's work.
        if threads == Threads::ONE || self.stats_.clocks || self.stats_.census {
            return Ok(());
        }
        let load = self
            .remaining(program)
            .map(|(_, body)| body.instructions.len())
            .sum::<usize>();
        let threads = threads.for_load(load, THREAD_LOAD);
        if threads == Threads::ONE {
            return Ok(());
        }
        let symbols: Vec<u32> = self.remaining(program).map(|(symbol, _)| symbol).collect();
        for &symbol in &symbols {
            crate::compat::cpp_try!(self.legalize(program, symbol));
        }
        let p: &Program = program;
        let mut pending = Vec::with_capacity(symbols.len());
        let mut weights = Vec::with_capacity(symbols.len());
        for symbol in symbols {
            let extra_preserved = self.extra_preserved(p, symbol);
            let thunk = if extra_preserved == 0 {
                crate::compat::cpp_try!(self.jump_thunk(p, symbol))
            } else {
                None
            };
            let split_cold = self.can_split_cold(p, symbol);
            let detail = p.symbols[symbol as usize].detail as usize;
            let insts = p.functions[detail]
                .body
                .get()
                .map_or(0, |body| body.instructions.len() as u32);
            weights.push(if thunk.is_some() { 0 } else { insts });
            pending.push(Pending {
                symbol,
                extra_preserved,
                thunk,
                split_cold,
            });
        }
        let selection = self.selection_;
        let emit_cfg = WorkerEmitConfig {
            target: self.image_.target,
            eh_model: self.eh_model_,
            red_zone: self.emitter_.red_zone_,
            emit_options: self.emitter_.code_options_,
            runtime: self.runtime_,
            parallel_encode: !target_model_h::is_i386(self.image_.target) && !self.assembly_text_,
        };
        let emitted = in_order_weighted(
            threads,
            pending.len(),
            &weights,
            WorkerState::new,
            |own: &mut WorkerState, index, selected: &mut Selected| {
                let function = &pending[index];
                selected.done = false;
                selected.encoded = false;
                if function.thunk.is_some() {
                    return;
                }
                // An error rests on its thread: the compiling one meets it
                // again when the function's turn comes.
                if own.selector.is_none() {
                    own.selector = selection.selector().ok();
                }
                let Some(selector) = &mut own.selector else {
                    return;
                };
                let (mir, extra) = (&mut selected.mir, function.extra_preserved);
                let ok = selector.select(p, function.symbol, mir, extra).is_ok();
                // Functions whose inline assembly owns a separate module
                // must be selected by the compiling thread's selector so
                // multiple sites of one statement share their module owner.
                let has_inline_module = ok
                    && mir.assembly.get().is_some_and(|asm| {
                        asm.plans
                            .iter()
                            .any(|plan| plan.get().is_some_and(|pl| pl.module.is_some()))
                    });
                if !ok || has_inline_module {
                    return;
                }
                selected.done = true;
                if emit_cfg.parallel_encode && mir.code_labels.is_empty() {
                    own.mini.reset_mini(emit_cfg.target, function.symbol);
                    if !own.emitter_ready {
                        own.emitter.set_eh_model(emit_cfg.eh_model);
                        own.emitter.set_red_zone(emit_cfg.red_zone);
                        own.emitter
                            .set_code_options(&own.mini, emit_cfg.emit_options);
                        own.emitter_ready = true;
                    }
                    own.emitter.set_split_cold_for_fn(function.split_cold);
                    selected.emit_stats = EmitStats::default();
                    let ok = {
                        let mut view = Emitting::begin(
                            &mut own.emitter,
                            mir,
                            &mut own.mini,
                            &emit_cfg.runtime,
                            &mut selected.emit_stats,
                        );
                        view.emit(mir).is_ok()
                    };
                    if ok && own.emitter.inline_modules_.is_empty() {
                        own.mini.swap_mini_output(&mut selected.mini);
                        std::mem::swap(&mut selected.unwind, &mut own.emitter.unwind_);
                        std::mem::swap(&mut selected.cold_unwind, &mut own.emitter.cold_unwind_);
                        std::mem::swap(&mut selected.locations, &mut own.emitter.locations_);
                        selected.calls_out = own.emitter.calls_out_;
                        selected.omit_fp = own.emitter.omit_fp_;
                        selected.save_shift = own.emitter.save_shift_;
                        selected.hot_local_sym = own.emitter.hot_local_sym_;
                        selected.cold_sym = own.emitter.cold_sym_;
                        selected.cold_start = own.emitter.cold_start_;
                        selected.cold_end = own.emitter.cold_end_;
                        selected.encoded = true;
                    }
                }
            },
            |index, selected| self.take_selected(p, &pending[index], selected),
        );
        // The threads read the program up to the last function; the object
        // is written without the bodies.
        for function in &pending {
            let detail = program.symbols[function.symbol as usize].detail as usize;
            program.functions[detail].body.reset(None);
        }
        emitted
    }

    /// Emits a function in its turn, selecting/encoding it here if no thread has.
    fn take_selected(
        &mut self,
        p: &Program,
        function: &Pending,
        selected: &mut Selected,
    ) -> Result<(), Error> {
        let symbol = function.symbol;
        if let Some((thunk, shared)) = function.thunk {
            return self.emit_thunk(symbol, thunk, shared);
        }
        std::mem::swap(&mut self.mir_, &mut selected.mir);
        if selected.encoded {
            let (new_base, hot_local, cold_sym) = crate::compat::cpp_try!(self.image_.splice_mini(
                &selected.mini,
                selected.hot_local_sym,
                selected.cold_sym,
            ));
            std::mem::swap(&mut self.emitter_.unwind_, &mut selected.unwind);
            std::mem::swap(&mut self.emitter_.cold_unwind_, &mut selected.cold_unwind);
            std::mem::swap(&mut self.emitter_.locations_, &mut selected.locations);
            self.emitter_.inline_modules_.clear();
            self.emitter_.asm_.strings_.clear();
            self.emitter_.calls_out_ = selected.calls_out;
            self.emitter_.omit_fp_ = selected.omit_fp;
            self.emitter_.save_shift_ = selected.save_shift;
            self.emitter_.hot_local_sym_ = hot_local;
            self.emitter_.cold_sym_ = cold_sym;
            if cold_sym != kNoId {
                self.emitter_.cold_start_ = new_base.wrapping_add(selected.cold_start);
                self.emitter_.cold_end_ = new_base.wrapping_add(selected.cold_end);
            } else {
                self.emitter_.cold_start_ = 0;
                self.emitter_.cold_end_ = 0;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.emit.code_bytes = self
                    .stats_
                    .emit
                    .code_bytes
                    .wrapping_add(selected.emit_stats.code_bytes);
                self.stats_.emit.returns = self
                    .stats_
                    .emit
                    .returns
                    .wrapping_add(selected.emit_stats.returns);
                self.stats_.emit.tail_jumps = self
                    .stats_
                    .emit
                    .tail_jumps
                    .wrapping_add(selected.emit_stats.tail_jumps);
                self.stats_.emit.short_branches = self
                    .stats_
                    .emit
                    .short_branches
                    .wrapping_add(selected.emit_stats.short_branches);
                self.stats_.emit.long_branches = self
                    .stats_
                    .emit
                    .long_branches
                    .wrapping_add(selected.emit_stats.long_branches);
                self.stats_.emit.fixups = self
                    .stats_
                    .emit
                    .fixups
                    .wrapping_add(selected.emit_stats.fixups);
                self.stats_.emit.scratch_carried_reloads = self
                    .stats_
                    .emit
                    .scratch_carried_reloads
                    .wrapping_add(selected.emit_stats.scratch_carried_reloads);
            }
            let res = self.record_function(p, symbol);
            std::mem::swap(&mut self.emitter_.unwind_, &mut selected.unwind);
            std::mem::swap(&mut self.emitter_.cold_unwind_, &mut selected.cold_unwind);
            std::mem::swap(&mut self.emitter_.locations_, &mut selected.locations);
            std::mem::swap(&mut self.mir_, &mut selected.mir);
            return res;
        }
        if !selected.done {
            crate::compat::cpp_try!(self.selector_.as_mut().unwrap().select(
                p,
                symbol,
                &mut self.mir_,
                function.extra_preserved,
            ));
        }
        crate::compat::cpp_try!(self.encode(p, symbol));
        crate::compat::cpp_try!(self.record_function(p, symbol));
        std::mem::swap(&mut self.mir_, &mut selected.mir);
        Ok(())
    }

    /// The functions with bodies not yet emitted, in the program's order.
    fn remaining<'p>(
        &self,
        p: &'p Program,
    ) -> impl Iterator<Item = (u32, &'p FunctionBody)> + use<'_, 'p> {
        p.order.iter().filter_map(|&symbol| {
            let record = &p.symbols[symbol as usize];
            if record.kind != SymbolKind::FunctionDefinition
                || self
                    .emitted_
                    .get(symbol as usize)
                    .is_some_and(|&done| done != 0)
            {
                return None;
            }
            let body = p.functions[record.detail as usize].body.get();
            Some((symbol, body.expect("a definition to emit has a body")))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use urc_lowir::lowir_text_reader_cpp::read_program_text;

    fn compile_linux_o3(source: &str, function_sections: bool) -> ObjectFile {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"section_opt_test.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        program.target = Target::Linux;
        let mut out = ObjectFile::new().unwrap();
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            None,
            (EhModel::Host, 3, true),
            (Target::Linux, true, function_sections),
            X86CodeOptions::default(),
        )
        .unwrap();
        assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
        out
    }

    fn sec_name(out: &ObjectFile, idx: usize) -> &[u8] {
        CStr::from_bytes_until_nul(&out.strings[out.sections[idx].name as usize..])
            .unwrap()
            .to_bytes()
    }

    fn switch_fn(name: &str, bias: i64, panic_code: i32) -> String {
        format!(
            "function @{name}(%op : u32, %x : i64) -> i64 [no_inline=yes] {{
  block ^entry:
    %b = call i64 @work(%x)
    switch %op, ^cold_panic, 0:^c0, 1:^c1, 2:^c2, 3:^c3, 4:^c4, 5:^c5, 6:^c6, 7:^c7
  block ^c0:
    %r0 = binary add i64 %b, {}
    return i64 %r0
  block ^c1:
    %r1 = binary sub i64 %b, {}
    return i64 %r1
  block ^c2:
    %r2 = binary mul i64 %b, 3
    return i64 %r2
  block ^c3:
    %r3 = binary xor i64 %b, 29
    return i64 %r3
  block ^c4:
    %r4 = binary shl i64 %b, 2
    return i64 %r4
  block ^c5:
    %r5 = binary ushr i64 %b, 1
    return i64 %r5
  block ^c6:
    %r6 = binary or i64 %b, 7
    return i64 %r6
  block ^c7:
    %r7 = binary and i64 %b, 255
    return i64 %r7
  block ^cold_panic:
    call void @panic_cold({panic_code})
    unreachable
}}\n",
            bias + 11,
            bias + 13,
        )
    }

    #[test]
    fn function_sections_emit_per_fn_rodata_jump_tables_split_cold_and_preserve_eh_lsda() {
        let mut source = String::from(
            "declare function @panic_cold(%code : i32) -> void [return=noreturn]\n\
             declare function @work(%x : i64) -> i64\n\
             declare function @may_throw(%x : i64) -> i64\n\
             declare function @cleanup(%x : i64) -> void [unwind=no]\n",
        );
        source.push_str(&switch_fn("dispatch_a", 0, 1));
        source.push_str(&switch_fn("dispatch_b", 100, 2));
        source.push_str(
            r#"
function @eh_dispatch(%op : u32, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    eh_cleanup ^clean
    %b = call i64 @may_throw(%x)
    eh_end
    switch %op, ^def, 0:^c0, 1:^c1, 2:^c2, 3:^c3, 4:^c4, 5:^c5, 6:^c6, 7:^c7
  block ^c0:
    %r0 = binary add i64 %b, 1
    return i64 %r0
  block ^c1:
    %r1 = binary sub i64 %b, 2
    return i64 %r1
  block ^c2:
    %r2 = binary mul i64 %b, 7
    return i64 %r2
  block ^c3:
    %r3 = binary xor i64 %b, 9
    return i64 %r3
  block ^c4:
    %r4 = binary shl i64 %b, 1
    return i64 %r4
  block ^c5:
    %r5 = binary ushr i64 %b, 4
    return i64 %r5
  block ^c6:
    %r6 = binary or i64 %b, 3
    return i64 %r6
  block ^c7:
    %r7 = binary and i64 %b, 63
    return i64 %r7
  block ^def:
    return i64 %b
  block ^clean:
    call void @cleanup(%x)
    resume
}

function @pruned_internal(%op : u32, %x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    switch %op, ^cold_panic, 0:^c0, 1:^c1, 2:^c2, 3:^c3, 4:^c4, 5:^c5, 6:^c6, 7:^c7
  block ^c0:
    return i64 10
  block ^c1:
    return i64 20
  block ^c2:
    return i64 30
  block ^c3:
    return i64 40
  block ^c4:
    return i64 50
  block ^c5:
    return i64 60
  block ^c6:
    return i64 70
  block ^c7:
    return i64 80
  block ^cold_panic:
    call void @panic_cold(9)
    unreachable
}
"#,
        );
        let out = compile_linux_o3(&source, true);
        let find_fn_sec = |want: &[u8]| -> u32 {
            out.symbols
                .iter()
                .find(|s| {
                    CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                        .unwrap()
                        .to_bytes()
                        == want
                })
                .expect("function symbol missing")
                .section
        };
        let sec_a = find_fn_sec(b"dispatch_a");
        let sec_b = find_fn_sec(b"dispatch_b");
        let sec_eh = find_fn_sec(b"eh_dispatch");
        assert!(sec_a != sec_b && sec_a != sec_eh && sec_b != sec_eh);

        // 3 live hot .text sections (pruned_internal dropped) and 2 separate .text.unlikely sections.
        let text_secs: Vec<u32> = (1..out.sections.len())
            .filter(|&i| sec_name(&out, i) == b".text")
            .map(|i| i as u32)
            .collect();
        let unlikely_secs: Vec<u32> = (1..out.sections.len())
            .filter(|&i| sec_name(&out, i) == b".text.unlikely")
            .map(|i| i as u32)
            .collect();
        assert_eq!(text_secs.len(), 3, "expected 3 per-function .text sections");
        assert_eq!(
            unlikely_secs.len(),
            2,
            "expected dispatch_a and dispatch_b to split into separate .text.unlikely sections while eh_dispatch stays unsplit"
        );

        // Each live switch function owns its own separate .rodata jump-table section (no inline 0xcc padding in .text, GC-isolated).
        let jt_secs: Vec<u32> = (1..out.sections.len())
            .filter(|&i| sec_name(&out, i) == b".rodata")
            .map(|i| i as u32)
            .collect();
        assert_eq!(
            jt_secs.len(),
            3,
            "expected 3 separate .rodata jump-table sections (pruned_internal omitted)"
        );
        for &jt in &jt_secs {
            let sec = &out.sections[jt as usize];
            assert_eq!(sec.size, 32);
            assert!(sec.align >= 4);
            assert_eq!(sec.relocations.len(), 8);
            assert!(
                sec.relocations
                    .iter()
                    .all(|r| r.r#type == object::R_X86_64_PC32)
            );
        }
        // Verify each function's .text references a distinct .rodata jump-table section.
        let referenced_rodata = |text_idx: u32| -> u32 {
            out.sections[text_idx as usize]
                .relocations
                .iter()
                .map(|r| out.symbols[r.symbol as usize].section)
                .find(|s| jt_secs.contains(s))
                .expect("expected relocation to .rodata jump table")
        };
        let jt_a = referenced_rodata(sec_a);
        let jt_b = referenced_rodata(sec_b);
        let jt_eh = referenced_rodata(sec_eh);
        assert!(jt_a != jt_b && jt_a != jt_eh && jt_b != jt_eh);
        // Verify jt_a only points back into dispatch_a's sections (never dispatch_b or eh_dispatch).
        for rel in &out.sections[jt_a as usize].relocations {
            let target_sec = out.symbols[rel.symbol as usize].section;
            assert!(target_sec == sec_a || unlikely_secs.contains(&target_sec));
            assert!(target_sec != sec_b && target_sec != sec_eh);
        }

        // Ordered LSDA for eh_dispatch links to sec_eh via SHF_LINK_ORDER, and all 5 code ranges have FDEs with addend 0.
        let lsda_idx = (1..out.sections.len())
            .find(|&i| sec_name(&out, i) == b".gcc_except_table.urc.ordered")
            .expect("ordered LSDA section missing");
        assert_eq!(out.sections[lsda_idx].link_order, sec_eh);
        let eh_frame_idx = (1..out.sections.len())
            .find(|&i| sec_name(&out, i) == b".eh_frame")
            .expect(".eh_frame missing");
        let fde_pcs: Vec<(u32, i64)> = out.sections[eh_frame_idx]
            .relocations
            .iter()
            .filter(|r| {
                r.r#type == object::R_X86_64_PC32
                    && out.symbols[r.symbol as usize].r#type == SymbolType::Section
            })
            .map(|r| (out.symbols[r.symbol as usize].section, r.addend))
            .collect();
        for &code_sec in text_secs.iter().chain(unlikely_secs.iter()) {
            assert!(
                fde_pcs.contains(&(code_sec, 0)),
                "expected FDE with addend 0 for section {code_sec}, got {fde_pcs:?}"
            );
        }
        let mut elf_bytes = Vec::new();
        crate::elf_object_h::encode_elf_object(&out, &mut elf_bytes).unwrap();
        assert!(elf_bytes.starts_with(b"\x7fELF"));
    }

    #[test]
    fn o3_aligns_hot_uncounted_loops_to_32b_window_in_nonleaf_and_eh_functions() {
        let source = r#"
declare function @prepare(%x : i64) -> i64
declare function @cleanup(%x : i64) -> void [unwind=no]
declare function @step_hook(%i : i64) -> void

function @nonleaf_hot_scan(%p : ptr, %n : i64, %stop : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %bound = call i64 @prepare(%n)
    %empty = cmp eq i64 %bound, 0
    branch %empty, ^miss, ^scan
  block ^scan:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %q = index u8 %p, %i
    %c = load u8 %q
    %hit = cmp eq u8 %c, %stop
    branch %hit, ^found, ^latch
  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %bound
    branch %more, ^scan, ^miss
  block ^found:
    return i64 %i
  block ^miss:
    return i64 -1
}

function @nonleaf_padded_scan(%p : ptr, %n : i64, %stop : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %raw = call i64 @prepare(%n)
    %bound = binary and i64 %raw, 65535
    %empty = cmp eq i64 %bound, 0
    branch %empty, ^miss, ^scan
  block ^scan:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %q = index u8 %p, %i
    %c = load u8 %q
    %hit = cmp eq u8 %c, %stop
    branch %hit, ^found, ^latch
  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %bound
    branch %more, ^scan, ^miss
  block ^found:
    return i64 %i
  block ^miss:
    return i64 -1
}

function @eh_hot_scan(%p : ptr, %n : i64, %stop : u8) -> i64 [no_inline=yes] {
  block ^entry:
    eh_cleanup ^clean
    %bound = call i64 @prepare(%n)
    eh_end
    %empty = cmp eq i64 %bound, 0
    branch %empty, ^miss, ^scan
  block ^scan:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %q = index u8 %p, %i
    %c = load u8 %q
    %hit = cmp eq u8 %c, %stop
    branch %hit, ^found, ^latch
  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %bound
    branch %more, ^scan, ^miss
  block ^found:
    return i64 %i
  block ^miss:
    return i64 -1
  block ^clean:
    call void @cleanup(%n)
    resume
}

function @call_in_loop_scan(%p : ptr, %n : i64, %stop : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq i64 %n, 0
    branch %empty, ^miss, ^scan
  block ^scan:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %q = index u8 %p, %i
    %c = load u8 %q
    %hit = cmp eq u8 %c, %stop
    branch %hit, ^found, ^latch
  block ^latch:
    call void @step_hook(%i)
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %n
    branch %more, ^scan, ^miss
  block ^found:
    return i64 %i
  block ^miss:
    return i64 -1
}
"#;
        let out = compile_linux_o3(source, true);
        let fn_section = |want: &[u8]| -> &object::Section {
            let sym = out
                .symbols
                .iter()
                .find(|s| {
                    CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                        .unwrap()
                        .to_bytes()
                        == want
                })
                .expect("function symbol missing");
            &out.sections[sym.section as usize]
        };

        // Both non-leaf and unwindable functions with hot call-free uncounted loops receive 32B fetch-window alignment (not 16, not 64).
        let nonleaf_sec = fn_section(b"nonleaf_hot_scan");
        let padded_sec = fn_section(b"nonleaf_padded_scan");
        let eh_sec = fn_section(b"eh_hot_scan");
        let call_loop_sec = fn_section(b"call_in_loop_scan");
        assert_eq!(
            nonleaf_sec.align, 32,
            "expected 32B fetch-window alignment for hot uncounted loop in non-leaf function"
        );
        assert_eq!(
            padded_sec.align, 32,
            "expected 32B fetch-window alignment for boundary-straddling loop in non-leaf function"
        );
        assert_eq!(
            eh_sec.align, 32,
            "expected 32B fetch-window alignment for hot uncounted loop in unwindable EH function"
        );
        assert_eq!(
            call_loop_sec.align, 16,
            "loop containing a hot call must not receive 32B fetch-window alignment"
        );

        // Verify each backward short conditional branch (`jcc rel8` = 0x70..=0x7f <neg_rel8>) and its loop head fit inside one 32B fetch window.
        for (label, bytes) in [
            ("nonleaf_hot_scan", &nonleaf_sec.bytes),
            ("nonleaf_padded_scan", &padded_sec.bytes),
            ("eh_hot_scan", &eh_sec.bytes),
        ] {
            let call_end = bytes
                .windows(5)
                .position(|w| w == [0xe8, 0, 0, 0, 0])
                .expect("call prepare")
                + 5;
            let latch = (call_end..bytes.len().saturating_sub(1))
                .find(|&pos| {
                    (0x70..=0x7f).contains(&bytes[pos])
                        && (-30..=-4).contains(&(bytes[pos + 1] as i8))
                })
                .unwrap_or_else(|| panic!("missing short jcc back-edge in {label}: {bytes:02x?}"));
            let disp = i64::from(bytes[latch + 1] as i8);
            let head = ((latch + 2) as i64 + disp) as usize;
            let end = latch + 2;
            assert!(
                head >= call_end && end - head <= 32,
                "unexpected back-edge [{head}..{end}) in {label}"
            );
            assert_eq!(
                head / 32,
                (end - 1) / 32,
                "{label} loop [{head}..{end}) crosses 32B fetch window boundary"
            );
        }
    }
}
