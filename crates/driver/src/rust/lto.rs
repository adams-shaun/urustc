//! Cross-crate link-time optimization (`-C lto`).
//!
//! When linking a leaf target (`bin`, `cdylib` or `staticlib`) with LTO
//! enabled, every static `.rlib` dependency carrying a [`archive::LOWIR_MEMBER`]
//! member has its pre-optimization LowIR extracted, parsed and merged into the
//! root crate's [`Program`]. Non-root definitions are internalized to
//! [`SBM_INTERNAL`] so the LowIR optimizer can inline, specialize and prune
//! across crate boundaries before compiling one combined object.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use urc_codegen_native::native_program::Placement;
use urc_common::compat::byte_string::ByteString;
use urc_frontend_rust::metadata::extent::MEMBER;
use urc_lowir::ProgramMerger;
use urc_lowir::ir_symbol_model_h::{
    SBM_INTERNAL, SF_OBJECT_ROOT, SF_REPLACEABLE, SR_NONE, SV_DEFAULT,
};
use urc_lowir::lowir_instruction_h::{SymbolId, kNoId};
use urc_lowir::lowir_program_h::{Program, SymbolKind};
use urc_lowir::lowir_text_reader_cpp::read_program_text;

use super::archive::{self, Entry};
use super::libraries::{LinkPlan, Set};
use super::object::{self, Code};
use super::options::{CrateType, Options};
use super::unit::Outcome;
use super::{bundle, inspect, platform};

/// Standard Rust runtime symbols that non-LTO sysroot archives may call.
const RUNTIME_EXPORTS: &[&[u8]] = &[
    b"main",
    b"rust_begin_unwind",
    b"rust_eh_personality",
    b"__rust_alloc",
    b"__rust_dealloc",
    b"__rust_realloc",
    b"__rust_alloc_zeroed",
    b"__rust_alloc_error_handler",
    b"__rust_no_alloc_shim_is_unstable_v2",
    b"__rg_oom",
];

/// The combined LTO object and filtered linker archive list.
pub struct Prepared {
    pub object: Vec<u8>,
    pub archives: Vec<PathBuf>,
    temp_dir: Option<PathBuf>,
    save_temps: bool,
}

impl Drop for Prepared {
    fn drop(&mut self) {
        if !self.save_temps
            && let Some(dir) = &self.temp_dir
        {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

struct ExtractedUnit {
    crate_idx: usize,
    source_name: String,
    lowir: Vec<u8>,
}

/// Merges LTO-capable static `.rlib`s into `outcome`'s program, internalizes
/// non-root definitions, compiles the combined object once and strips merged
/// pure-Rust `.rlib`s from the linker inputs.
pub fn prepare(
    options: &Options,
    (output, kind): (&Path, CrateType),
    set: &Set,
    outcome: &Outcome,
    plan: &LinkPlan,
    kept: &[String],
) -> Result<Prepared, String> {
    let (mut root_program, mut code) = take_or_parse_root(options, kind, outcome)?;
    code.placement = Placement {
        pic: kind == CrateType::Cdylib,
        loaded: kind != CrateType::Bin,
        movable: true,
        ..Placement::default()
    };

    let mut temp_dir: Option<PathBuf> = None;
    let mut extracted = Vec::new();
    let mut is_lto = vec![false; plan.needed.len()];
    let mut archive_replacements: HashMap<PathBuf, Option<PathBuf>> = HashMap::new();

    for (pos, (&crate_idx, archive_path)) in
        plan.static_crates.iter().zip(&plan.archives).enumerate()
    {
        if archive_path.starts_with(&set.folder) {
            continue;
        }
        let bytes = std::fs::read(archive_path)
            .map_err(|err| format!("cannot read {}: {err}", archive_path.display()))?;
        let members = archive::members(&bytes)
            .map_err(|why| format!("cannot read {}: {why}", archive_path.display()))?;
        let Some((_, lowir_member)) = members
            .iter()
            .find(|(name, _)| name == archive::LOWIR_MEMBER)
        else {
            continue;
        };
        let lowir = object::content(lowir_member)
            .ok_or_else(|| {
                format!(
                    "malformed {} in {}",
                    archive::LOWIR_MEMBER,
                    archive_path.display()
                )
            })?
            .to_vec();

        is_lto[crate_idx] = true;
        let replacement = repack_bundled_native(
            options,
            kind,
            output,
            pos,
            &members,
            archive_path,
            &mut temp_dir,
        )?;
        archive_replacements.insert(archive_path.clone(), replacement);
        extracted.push(ExtractedUnit {
            crate_idx,
            source_name: archive_path.display().to_string(),
            lowir,
        });
    }

    let exposed_crates = non_lto_dependency_closure(plan, &is_lto);
    let mut protected_symbols = HashSet::new();
    let mut merger = ProgramMerger::new(&mut root_program);

    for (idx, unit) in extracted.into_iter().enumerate() {
        let dep_program = parse_lowir(&unit.lowir, &unit.source_name)?;
        let exposed = exposed_crates[unit.crate_idx];
        let ext_defs = if exposed {
            external_definition_indices(&dep_program)
        } else {
            Vec::new()
        };
        let sym_map = merger
            .merge(dep_program, (idx + 1) as u32)
            .map_err(|err| format!("LTO merge failed for {}: {err}", unit.source_name))?;
        if exposed {
            for src_idx in ext_defs {
                protected_symbols.insert(sym_map[src_idx]);
            }
        }
    }

    internalize(
        &mut root_program,
        outcome,
        plan,
        kept,
        &mut protected_symbols,
    );

    let mut compiled = object::compile(root_program, code)?;
    inspect::write_object(&compiled.bytes)?;
    object::bind_personality(&mut compiled.bytes);

    let mut archives = Vec::with_capacity(plan.inputs.len());
    for input in &plan.inputs {
        match archive_replacements.get(input) {
            None => archives.push(input.clone()),
            Some(Some(native_only)) => archives.push(native_only.clone()),
            Some(None) => {}
        }
    }

    Ok(Prepared {
        object: compiled.bytes,
        archives,
        temp_dir,
        save_temps: options.codegen.save_temps,
    })
}

fn take_or_parse_root(
    options: &Options,
    kind: CrateType,
    outcome: &Outcome,
) -> Result<(Program, Code), String> {
    if let Some(parked) = outcome.program.borrow_mut().take() {
        return Ok(*parked);
    }
    let program = parse_lowir(&outcome.lowir, "<root>")?;
    let code = Code {
        level: options.codegen.opt_level,
        sections: true,
        placement: Placement {
            pic: kind == CrateType::Cdylib,
            loaded: kind != CrateType::Bin,
            movable: true,
            ..Placement::default()
        },
        members: false,
        threads: inspect::threads(),
    };
    Ok((program, code))
}

fn parse_lowir(bytes: &[u8], source_label: &str) -> Result<Program, String> {
    let mut program = Program::new().map_err(|_| String::from("the compiler is out of memory"))?;
    let text = ByteString::from_bytes(bytes)
        .map_err(|_| format!("LowIR size limit exceeded in {source_label}"))?;
    let name = ByteString::from_bytes(source_label.as_bytes())
        .map_err(|_| String::from("the compiler is out of memory"))?;
    let mut error = ByteString::new();
    match read_program_text(&mut program, &text, &name, &mut error) {
        Ok(true) => Ok(program),
        Ok(false) => Err(format!(
            "invalid embedded LowIR in {source_label}: {}",
            String::from_utf8_lossy(error.as_bytes())
        )),
        Err(_) => Err(String::from("the compiler is out of memory")),
    }
}

/// Repacks any non-Rust native `.o` members bundled inside an LTO-merged `.rlib`
/// into a temporary `.a` archive, returning `None` when the `.rlib` is pure Rust.
fn repack_bundled_native(
    options: &Options,
    kind: CrateType,
    output: &Path,
    pos: usize,
    members: &[(String, &[u8])],
    archive_path: &Path,
    temp_dir: &mut Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    let mut skipped_unit = false;
    let mut next_part = 0usize;
    let mut in_rust_parts = false;
    let mut native_entries: Vec<Entry<'_>> = Vec::new();

    for (name, member) in members {
        if name == MEMBER || name == archive::LOWIR_MEMBER {
            continue;
        }
        if !skipped_unit && name == archive::OBJECT {
            skipped_unit = true;
            in_rust_parts = true;
            continue;
        }
        if in_rust_parts && *name == format!("part{next_part}.o") {
            next_part += 1;
            continue;
        }
        in_rust_parts = false;

        if object::content(member).is_some() {
            if kind == CrateType::Staticlib {
                native_entries.push(Entry {
                    name: name.clone(),
                    parts: vec![(*member).into()],
                    defines: Vec::new(),
                });
            }
            continue;
        }

        let entry = bundle::entry(options.platform, name.clone(), member)
            .map_err(|why| bundle::failed(archive_path, &why))?;
        native_entries.push(entry);
    }

    if native_entries.is_empty() {
        return Ok(None);
    }

    let dir = match temp_dir {
        Some(dir) => dir,
        None => {
            let mut path = output.as_os_str().to_owned();
            path.push(format!(".urustc-lto-{}", platform::process()));
            let path = PathBuf::from(path);
            std::fs::create_dir_all(&path)
                .map_err(|err| format!("cannot create {}: {err}", path.display()))?;
            temp_dir.insert(path)
        }
    };
    let out_path = dir.join(format!("native-{pos}.a"));
    let archive = archive::write(options.platform, &native_entries)?;
    std::fs::write(&out_path, archive)
        .map_err(|err| format!("cannot write {}: {err}", out_path.display()))?;
    Ok(Some(out_path))
}

/// Marks LTO crates in `plan.needed` that are transitively depended on by any
/// non-LTO crate in `plan.needed`.
fn non_lto_dependency_closure(plan: &LinkPlan, is_lto: &[bool]) -> Vec<bool> {
    let at_to_idx: HashMap<u32, usize> = plan
        .needed
        .iter()
        .enumerate()
        .map(|(idx, krate)| (krate.at, idx))
        .collect();
    let mut exposed = vec![false; plan.needed.len()];
    let mut stack: Vec<usize> = (0..plan.needed.len()).filter(|&idx| !is_lto[idx]).collect();
    while let Some(curr) = stack.pop() {
        for &dep_at in &plan.needed[curr].needs {
            if let Some(&dep_idx) = at_to_idx.get(&dep_at)
                && !exposed[dep_idx]
            {
                exposed[dep_idx] = true;
                stack.push(dep_idx);
            }
        }
    }
    exposed
}

fn external_definition_indices(program: &Program) -> Vec<usize> {
    let mut indices = Vec::new();
    if let Some(module) = program.assembly.get() {
        for af in &module.functions {
            let idx = af.symbol as usize;
            if program.symbols[idx].metadata.facts.binding != SBM_INTERNAL {
                indices.push(idx);
            }
        }
    }
    for (idx, sym) in program.symbols.iter().enumerate() {
        if sym.metadata.facts.binding != SBM_INTERNAL
            && matches!(
                sym.kind,
                SymbolKind::FunctionDefinition | SymbolKind::GlobalDefinition
            )
        {
            indices.push(idx);
        }
    }
    indices
}

/// Marks non-root definitions [`SBM_INTERNAL`] so interprocedural passes and
/// dead-function pruning operate across the merged crate graph.
fn internalize(
    program: &mut Program,
    outcome: &Outcome,
    plan: &LinkPlan,
    kept: &[String],
    protected: &mut HashSet<SymbolId>,
) {
    let mut external_names: HashSet<&[u8]> = RUNTIME_EXPORTS.iter().copied().collect();
    for name in &outcome.link.exports {
        external_names.insert(name.as_bytes());
    }
    for &idx in &plan.static_crates {
        for name in &plan.needed[idx].link.exports {
            external_names.insert(name.as_bytes());
        }
    }
    for name in kept {
        external_names.insert(name.as_bytes());
    }

    let _ = program.for_each_assembly_symbol(|sym| {
        protected.insert(sym);
        Ok::<_, ()>(())
    });
    if let Some(module) = program.assembly.get() {
        for af in &module.functions {
            protected.insert(af.symbol);
        }
    }
    for binding in &program.function_bindings {
        if !binding.imported {
            protected.insert(binding.symbol);
        }
    }
    for alias in &program.aliases {
        if external_names.contains(program.spelling_bytes(alias.object)) {
            protected.insert(alias.target);
        }
    }
    for (idx, sym) in program.symbols.iter().enumerate() {
        if sym.metadata.tls_for != kNoId {
            protected.insert(idx as SymbolId);
            protected.insert(sym.metadata.tls_for);
        }
    }

    for idx in 0..program.symbols.len() {
        let id = idx as SymbolId;
        let sym = &program.symbols[idx];
        if !matches!(
            sym.kind,
            SymbolKind::FunctionDefinition | SymbolKind::GlobalDefinition
        ) || sym.metadata.facts.binding == SBM_INTERNAL
        {
            continue;
        }
        let facts = &sym.metadata.facts;
        if protected.contains(&id)
            || facts.role != SR_NONE
            || (facts.flags & (SF_OBJECT_ROOT.0 | SF_REPLACEABLE.0)) != 0
        {
            continue;
        }
        let eff = if sym.metadata.object != 0 {
            sym.metadata.object
        } else {
            sym.name
        };
        if external_names.contains(program.spelling_bytes(eff)) {
            continue;
        }
        program.symbols[idx].metadata.facts.binding = SBM_INTERNAL;
        program.symbols[idx].metadata.facts.visibility = SV_DEFAULT;
    }
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitCode};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::rust::platform::HOST;
    use crate::rust::sysroot::Sysroot;
    use crate::rust::{archive, bundle, install, object};

    static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

    const MINIMAL_CORE: &str = r#"#![feature(no_core, lang_items, auto_traits, intrinsics)]
#![no_core]
#[lang = "pointee_sized"] pub trait PointeeSized {}
#[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
#[lang = "sized"] pub trait Sized: MetaSized {}
#[lang = "copy"] pub trait Copy {}
impl Copy for i32 {}
impl Copy for bool {}
#[lang = "freeze"] pub unsafe auto trait Freeze {}
#[lang = "sync"] pub unsafe auto trait Sync {}
#[lang = "add"] pub trait Add<Rhs = Self> { type Output; fn add(self, rhs: Rhs) -> Self::Output; }
#[lang = "sub"] pub trait Sub<Rhs = Self> { type Output; fn sub(self, rhs: Rhs) -> Self::Output; }
#[lang = "mul"] pub trait Mul<Rhs = Self> { type Output; fn mul(self, rhs: Rhs) -> Self::Output; }
#[lang = "div"] pub trait Div<Rhs = Self> { type Output; fn div(self, rhs: Rhs) -> Self::Output; }
#[lang = "bitxor"] pub trait BitXor<Rhs = Self> { type Output; fn bitxor(self, rhs: Rhs) -> Self::Output; }
#[lang = "eq"] pub trait PartialEq<Rhs: PointeeSized = Self>: PointeeSized {
    fn eq(&self, other: &Rhs) -> bool;
}
impl Add for i32 { type Output = i32; fn add(self, rhs: i32) -> i32 { self + rhs } }
impl Sub for i32 { type Output = i32; fn sub(self, rhs: i32) -> i32 { self - rhs } }
impl Mul for i32 { type Output = i32; fn mul(self, rhs: i32) -> i32 { self * rhs } }
impl Div for i32 { type Output = i32; fn div(self, rhs: i32) -> i32 { self / rhs } }
impl BitXor for i32 { type Output = i32; fn bitxor(self, rhs: i32) -> i32 { self ^ rhs } }
impl PartialEq for i32 { fn eq(&self, other: &i32) -> bool { *self == *other } }
pub mod panic {
    #[lang = "panic_info"]
    pub struct PanicInfo;
}
pub mod prelude {
    pub mod rust_2021 {}
}
"#;

    struct WorkDir(PathBuf);

    impl WorkDir {
        fn new(tag: &str) -> Self {
            let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("urustc-lto-test-{tag}-{}-{id}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let core_dir = dir.join("sysroot/lib/rustlib/src/rust/library/core/src");
            std::fs::create_dir_all(&core_dir).expect("create core src");
            std::fs::write(core_dir.join("lib.rs"), MINIMAL_CORE).expect("write core");
            let abort_dir = dir
                .join("sysroot/lib/rustlib")
                .join(HOST.name())
                .join("lib/abort");
            std::fs::create_dir_all(&abort_dir).expect("create abort lib");
            let sysroot = Sysroot::find(Some(&dir.join("sysroot"))).expect("sysroot");
            assert_eq!(install::one(&sysroot, HOST, "abort:core"), Ok(true));
            build_stub_builtins(&dir, &sysroot);
            Self(dir)
        }

        fn sysroot(&self) -> PathBuf {
            self.0.join("sysroot")
        }

        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, text).expect("write source");
            path
        }

        fn run_urustc(&self, extra: &[&str]) {
            let sysroot = self.sysroot();
            let mut args: Vec<OsString> = vec![
                "--sysroot".into(),
                sysroot.into(),
                "--edition=2021".into(),
                "-Cpanic=abort".into(),
                "-Awarnings".into(),
            ];
            args.extend(extra.iter().map(OsString::from));
            let status = crate::rust::main(&args);
            assert_eq!(status, ExitCode::SUCCESS, "urustc failed for {extra:?}");
        }
    }

    impl Drop for WorkDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn build_stub_builtins(dir: &Path, sysroot: &Sysroot) {
        use crate::rust::files::{Files, Root, Sources};
        use crate::rust::hosted::CORE;
        use crate::rust::libraries::HOSTED;
        use crate::rust::object::Code;
        use urc_codegen_native::native_program::Placement;
        use urc_common::compat::threads::Threads;
        use urc_frontend_rust::compile::{Request, Until, View, Wants};
        use urc_frontend_rust::edition::Edition;
        use urc_frontend_rust::metadata::profiles::SourceRole;
        use urc_frontend_rust::metadata::{Entry, Extern, Graph};

        let set = sysroot.set(HOST, false);
        let src_path = dir.join("compiler_builtins.rs");
        let text = b"#![feature(no_core, compiler_builtins)]\n#![no_core]\n#![compiler_builtins]\n";
        std::fs::write(&src_path, text).expect("write stub builtins");
        let graph = Graph::load(
            HOST,
            &[Extern {
                alias: "core".into(),
                path: set.metadata("core"),
                prelude: Entry::Always,
            }],
            &[],
        )
        .expect("load core graph");
        let request = Request {
            view: View::LowIr,
            platform: HOST,
            features: None,
            cfg: Vec::new(),
            edition: Edition::E2024,
            crate_name: Some("compiler_builtins".into()),
            library: Some(HOSTED.into()),
            object: None,
            source: SourceRole::Client {
                name: "core".into(),
                disambiguator: CORE.into(),
                library: true,
            },
            guests: Vec::new(),
            procedural: Default::default(),
            cap_lints: true,
            unwind: false,
            wrapping: true,
            level: 3,
            until: Until::Lowered,
            wants: Wants {
                program: true,
                metadata: true,
                ..Wants::default()
            },
            threads: Threads::ONE,
            session: None,
        };
        let sources = Sources::new(Root {
            path: src_path,
            text: None,
        });
        let rmeta_path = set.metadata("compiler_builtins");
        let mut files = Files::unit(
            sources.clone(),
            Box::new(|bytes| std::fs::write(&rmeta_path, bytes).map_err(|e| e.to_string())),
        );
        let code = Code {
            level: 3,
            sections: true,
            placement: Placement {
                loaded: true,
                ..Placement::default()
            },
            members: false,
            threads: Threads::ONE,
        };
        let (_, obj) = crate::rust::unit::build(
            (&request, graph),
            &sources,
            &mut files,
            (code, &mut Vec::new()),
        )
        .expect("compile stub builtins");
        let meta = files.metadata.unwrap_or_default();
        let rlib = archive::library(HOST, &meta, None, &obj.bytes, Vec::new()).expect("rlib");
        std::fs::write(set.archive("compiler_builtins"), rlib).expect("write builtins rlib");
    }

    fn elf_main_call_and_rela(object_bytes: &[u8]) -> (bool, bool) {
        // Locate `main` via `SHT_SYMTAB` in the ELF64 relocatable object and
        // check both x86 `call` opcodes (`0xE8`, `0xFF 0x15`) and `SHT_RELA`
        // relocations inside `main`'s byte range.
        let word = |at: usize, len: usize| {
            let mut buf = [0u8; 8];
            buf[..len].copy_from_slice(&object_bytes[at..at + len]);
            u64::from_le_bytes(buf) as usize
        };
        let shoff = word(0x28, 8);
        let shentsize = word(0x3a, 2);
        let mut shnum = word(0x3c, 2);
        if shnum == 0 {
            shnum = word(shoff + 0x20, 8);
        }
        let sec_hdr = |idx: usize| shoff + idx * shentsize;
        let sec_bytes = |idx: usize| {
            let sh = sec_hdr(idx);
            &object_bytes[word(sh + 0x18, 8)..][..word(sh + 0x20, 8)]
        };
        let symtab_idx = (0..shnum)
            .find(|&idx| word(sec_hdr(idx) + 4, 4) == 2)
            .expect("missing SHT_SYMTAB in ELF64 object");
        let strtab = sec_bytes(word(sec_hdr(symtab_idx) + 0x28, 4));
        for sym in sec_bytes(symtab_idx).as_chunks::<24>().0 {
            let name_off = u32::from_le_bytes([sym[0], sym[1], sym[2], sym[3]]) as usize;
            let shndx = u16::from_le_bytes([sym[6], sym[7]]) as usize;
            if shndx == 0 || shndx >= shnum {
                continue;
            }
            let rest = &strtab[name_off..];
            let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
            if &rest[..end] == b"main" {
                let st_value = u64::from_le_bytes(sym[8..16].try_into().unwrap()) as usize;
                let st_size = u64::from_le_bytes(sym[16..24].try_into().unwrap()) as usize;
                let sec = sec_bytes(shndx);
                let range_end = if st_size > 0 {
                    st_value + st_size
                } else {
                    sec.len()
                };
                let code = &sec[st_value..range_end];
                // Match direct/GOT calls (`0xE8`, `0xFF 0x15`) and tail-call jumps (`0xE9`, `0xFF 0x25`).
                let has_call = code.contains(&0xE8)
                    || code.contains(&0xE9)
                    || code
                        .windows(2)
                        .any(|pair| pair == [0xFF, 0x15] || pair == [0xFF, 0x25]);
                let has_rela = (0..shnum).any(|idx| {
                    let sh = sec_hdr(idx);
                    word(sh + 4, 4) == 4
                        && word(sh + 0x2c, 4) == shndx
                        && sec_bytes(idx).as_chunks::<24>().0.iter().any(|rela| {
                            let off = u64::from_le_bytes(rela[0..8].try_into().unwrap()) as usize;
                            (st_value..range_end).contains(&off)
                        })
                });
                return (has_call, has_rela);
            }
        }
        panic!("missing defined `main` symbol in compiled ELF64 object");
    }

    #[test]
    fn cross_crate_fat_lto_inlines_prunes_and_executes() {
        let work = WorkDir::new("inline");
        // Non-`#[inline]` function with enough statements that frontend metadata
        // does not export an inlineable template copy: only LowIR LTO can inline it.
        let dep_src = work.write(
            "dep.rs",
            r#"#![no_std]
pub fn compute(x: i32) -> i32 {
    let mut a = x + 3;
    let mut b = a * 2;
    if b == 20 {
        a = a + 5;
        b = b - 4;
    } else {
        a = a - 1;
        b = b + 9;
    }
    let c = (a ^ 6) + (b / 2);
    let d = if c == 17 { c + 12 } else { c + 8 };
    let e = d + (x * 2) - 1;
    if e == 42 { e } else { e + 1 }
}

pub fn unused_api(y: i32) -> i32 {
    y * 17 + 5
}
"#,
        );
        let rlib = work.0.join("libdep.rlib");
        work.run_urustc(&[
            "--crate-type=rlib",
            "-O",
            "-Clinker-plugin-lto",
            dep_src.to_str().unwrap(),
            "-o",
            rlib.to_str().unwrap(),
        ]);

        let archive_bytes = std::fs::read(&rlib).expect("read rlib");
        let members = archive::members(&archive_bytes).expect("archive members");
        assert!(
            members
                .iter()
                .any(|(name, _)| name == archive::LOWIR_MEMBER),
            "libdep.rlib must embed lib.lowir"
        );

        let main_src = work.write(
            "main.rs",
            r#"#![no_std]
#![no_main]
extern crate dep;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    dep::compute(7)
}
"#,
        );

        // Control build without LTO: `main`'s unit.o must emit a cross-crate call.
        let bin_no_lto = work.0.join("app_no_lto");
        let no_lto_obj_path = work.0.join("app_no_lto.o");
        work.run_urustc(&[
            "--crate-type=bin",
            "-O",
            "-Clto=no",
            &format!("--emit=link,obj={}", no_lto_obj_path.display()),
            "--extern",
            &format!("dep={}", rlib.display()),
            main_src.to_str().unwrap(),
            "-o",
            bin_no_lto.to_str().unwrap(),
        ]);
        let no_lto_obj = std::fs::read(&no_lto_obj_path).expect("no-lto object");
        assert_eq!(
            elf_main_call_and_rela(&no_lto_obj),
            (true, true),
            "non-LTO control must emit a cross-crate call and relocation in `main`"
        );
        let status_no_lto = Command::new(&bin_no_lto).status().expect("run app_no_lto");

        // Fat LTO build: merges `lib.lowir`, internalizes `dep::*`, inlines `dep::compute`
        // into `main` (eliminating all calls in `.text.main`), and prunes `dep` symbols.
        let bin_lto = work.0.join("app_lto");
        work.run_urustc(&[
            "--crate-type=bin",
            "-O",
            "-Clto=fat",
            "--extern",
            &format!("dep={}", rlib.display()),
            main_src.to_str().unwrap(),
            "-o",
            bin_lto.to_str().unwrap(),
        ]);
        let status_lto = Command::new(&bin_lto).status().expect("run app_lto");
        assert_eq!(status_lto.code(), status_no_lto.code());
        assert_eq!(status_lto.code(), Some(42));

        // Also inspect the LTO object directly by compiling via `lto::prepare`
        // through `-C save-temps` / symbol scan on the linked ELF binary:
        // Verify zero `rgc$dep$` symbols and verify `.text.main` in LTO object has no call!
        let linked_elf = std::fs::read(&bin_lto).expect("read app_lto");
        assert!(
            !linked_elf
                .windows(b"rgc$dep$".len())
                .any(|w| w == b"rgc$dep$"),
            "LTO binary must prune internalized `dep` symbols"
        );

        // Inspect the combined LTO unit.o directly via `--crate-type=staticlib -O -Clto=fat`.
        let static_lto = work.0.join("libapp_lto.a");
        work.run_urustc(&[
            "--crate-type=staticlib",
            "-O",
            "-Clto=fat",
            "--extern",
            &format!("dep={}", rlib.display()),
            main_src.to_str().unwrap(),
            "-o",
            static_lto.to_str().unwrap(),
        ]);
        let static_bytes = std::fs::read(&static_lto).expect("read staticlib");
        let static_members = archive::members(&static_bytes).expect("staticlib members");
        let (_, lto_unit_obj) = static_members
            .iter()
            .find(|(name, _)| name.ends_with(".unit.o"))
            .expect("lto unit.o");
        assert_eq!(
            elf_main_call_and_rela(lto_unit_obj),
            (false, false),
            "fat LTO must inline `dep::compute` into `main` leaving zero calls or relocations"
        );
        let defs = object::definitions(lto_unit_obj);
        assert!(
            !defs.iter().any(|name| name.starts_with(b"rgc$dep$")),
            "fat LTO object must internalize/prune `dep` definitions: {defs:?}"
        );
    }

    #[test]
    fn lto_preserves_bundled_native_objects_and_skips_leaf_incremental_reuse() {
        let work = WorkDir::new("bundled");
        let cside_src = work.write(
            "cside.rs",
            r#"#![no_std]
#[no_mangle]
pub extern "C" fn bundled_c_bonus() -> i32 {
    9
}
"#,
        );
        let cside_obj_path = work.0.join("cside.o");
        work.run_urustc(&[
            "--crate-type=rlib",
            "--emit=obj",
            "-O",
            cside_src.to_str().unwrap(),
            "-o",
            cside_obj_path.to_str().unwrap(),
        ]);
        let cside_obj = std::fs::read(&cside_obj_path).expect("read cside.o");
        let c_entry = bundle::entry(HOST, "cside.o".into(), &cside_obj).expect("entry");
        let c_archive = archive::write(HOST, &[c_entry]).expect("libcside.a");
        let c_archive_path = work.0.join("libcside.a");
        std::fs::write(&c_archive_path, c_archive).expect("write libcside.a");

        let dep_src = work.write(
            "dep_c.rs",
            r#"#![no_std]
#[link(name = "cside", kind = "static")]
extern "C" {
    fn bundled_c_bonus() -> i32;
}

pub fn with_bonus(x: i32) -> i32 {
    x + unsafe { bundled_c_bonus() }
}
"#,
        );
        let rlib = work.0.join("libdep_c.rlib");
        work.run_urustc(&[
            "--crate-type=rlib",
            "-O",
            "-Clinker-plugin-lto",
            "-L",
            &format!("native={}", work.0.display()),
            dep_src.to_str().unwrap(),
            "-o",
            rlib.to_str().unwrap(),
        ]);

        // Remove original native files so the LTO link can succeed ONLY if it
        // preserves the bundled `cside.o` member inside `libdep_c.rlib`.
        std::fs::remove_file(&c_archive_path).unwrap();
        std::fs::remove_file(&cside_obj_path).unwrap();

        let main_src = work.write(
            "main_c.rs",
            r#"#![no_std]
#![no_main]
extern crate dep_c;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    dep_c::with_bonus(33)
}
"#,
        );
        let inc_dir = work.0.join("inc");
        let bin = work.0.join("app_c");
        work.run_urustc(&[
            "--crate-type=bin",
            "-O",
            "-Clto=fat",
            &format!("-Cincremental={}", inc_dir.display()),
            "--extern",
            &format!("dep_c={}", rlib.display()),
            main_src.to_str().unwrap(),
            "-o",
            bin.to_str().unwrap(),
        ]);
        let status = Command::new(&bin).status().expect("run app_c");
        assert_eq!(status.code(), Some(42));
        // Leaf LTO skips Reuse::open so no stale non-LTO incremental state is created.
        assert!(
            !Path::new(&inc_dir).exists(),
            "leaf LTO must not open incremental reuse store"
        );
    }
}
