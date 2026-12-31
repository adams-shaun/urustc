//! Cross-unit LowIR program merger for link-time optimization.

use std::collections::{HashMap, HashSet};
use std::fmt;

use super::asm_model_h::PieceKind;
use super::ir_symbol_model_h::{
    CRM_NORETURN, GSM_THREAD_LOCAL, SBM_INTERNAL, SBM_WEAK, SF_REPLACEABLE, SR_CPU_QUERY, SR_ENTRY,
    SR_NONE, SR_XSTATE_QUERY, SymbolRole, is_singleton_role, kSymbolRoleCount,
};
use super::lowir_assembly_h::{AssemblyFunction, AssemblyModule};
use super::lowir_instruction_h::{DebugLocation, SignatureId, SymbolId, kNoId};
use super::lowir_name_table_h::{NameId, NameTable};
use super::lowir_program_h::{
    EquivalentEntry, Function, FunctionBinding, FunctionBody, ObjectAlias, Program, SymbolKind,
    SymbolMetadata, is_function_kind, is_global_kind,
};
use super::lowir_types_h::{GlobalInit, IF_SIGNATURE, Opcode, ValueKind};
use crate::compat::byte_string::StringError;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, decimal};

/// Why two LowIR units could not be merged into one program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeError(pub String);

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MergeError {}

impl From<BadAlloc> for MergeError {
    fn from(_: BadAlloc) -> Self {
        Self("the compiler is out of memory".into())
    }
}

impl From<StringError> for MergeError {
    fn from(_: StringError) -> Self {
        Self("LowIR string length or memory limit exceeded".into())
    }
}

struct NameMapper<'a> {
    src: &'a NameTable,
    cache: Vec<NameId>,
}

impl<'a> NameMapper<'a> {
    fn new(src: &'a NameTable) -> Self {
        Self {
            src,
            cache: vec![0; src.size() as usize],
        }
    }

    fn map(&mut self, dst: &mut Program, id: NameId) -> Result<NameId, BadAlloc> {
        if id == 0 {
            return Ok(0);
        }
        let cached = self.cache[id as usize];
        if cached != 0 {
            return Ok(cached);
        }
        let mapped = dst.intern_name(self.src.spelling_bytes(id))?;
        self.cache[id as usize] = mapped;
        Ok(mapped)
    }

    fn disambiguated(
        &self,
        dst: &mut Program,
        unit_index: u32,
        src_id: u32,
        orig: NameId,
    ) -> Result<NameId, BadAlloc> {
        let orig_bytes = self.src.spelling_bytes(orig);
        let prefix = format!("_urc_lto.{unit_index}.{src_id}.");
        let mut buf = Vec::with_capacity(prefix.len() + orig_bytes.len() + 8);
        buf.extend_from_slice(prefix.as_bytes());
        buf.extend_from_slice(orig_bytes);
        let first = dst.intern_name(&buf)?;
        if dst.find_symbol(first) == kNoId {
            return Ok(first);
        }
        for attempt in 1u32.. {
            buf.clear();
            let extra = format!("_urc_lto.{unit_index}.{src_id}.{attempt}.");
            buf.extend_from_slice(extra.as_bytes());
            buf.extend_from_slice(orig_bytes);
            let candidate = dst.intern_name(&buf)?;
            if dst.find_symbol(candidate) == kNoId {
                return Ok(candidate);
            }
        }
        unreachable!()
    }
}

/// Whether two signatures in `prog` have compatible direct-call boundaries so
/// calls need no per-site `IF_SIGNATURE` override.
fn same_call_signature(prog: &Program, a_id: SignatureId, b_id: SignatureId) -> bool {
    if a_id == b_id {
        return true;
    }
    if a_id == kNoId || b_id == kNoId {
        return false;
    }
    let a = &prog.signatures[a_id as usize];
    let b = &prog.signatures[b_id as usize];
    if a.result != b.result
        || a.parameter_count != b.parameter_count
        || a.boundary.arity != b.boundary.arity
        || a.boundary.convention != b.boundary.convention
        || a.boundary.this_return != b.boundary.this_return
        || (a.boundary.returns == CRM_NORETURN) != (b.boundary.returns == CRM_NORETURN)
        || a.boundary.result_classes != b.boundary.result_classes
        || a.boundary.result_shape != b.boundary.result_shape
    {
        return false;
    }
    for i in 0..a.parameter_count as usize {
        let ap = &prog.parameters[a.first_parameter as usize + i];
        let bp = &prog.parameters[b.first_parameter as usize + i];
        if ap.r#type != bp.r#type
            || ap.metadata.pass != bp.metadata.pass
            || ap.metadata.classes != bp.metadata.classes
            || ap.metadata.shape != bp.metadata.shape
        {
            return false;
        }
    }
    true
}

fn same_convention(prog: &Program, a_id: SignatureId, b_id: SignatureId) -> bool {
    let a = &prog.signatures[a_id as usize].boundary;
    let b = &prog.signatures[b_id as usize].boundary;
    a.convention == b.convention && a.this_return == b.this_return
}

fn copy_signatures(
    dst: &mut Program,
    src: &Program,
    names: &mut NameMapper<'_>,
) -> Result<u32, BadAlloc> {
    let param_base = dst.parameters.len() as u32;
    for param in &src.parameters {
        let mut mapped = *param;
        mapped.name = names.map(dst, mapped.name)?;
        dst.parameters.add(mapped)?;
    }
    let sig_base = dst.signatures.len() as u32;
    for sig in &src.signatures {
        let mut mapped = *sig;
        mapped.first_parameter = if mapped.parameter_count == 0 {
            0
        } else {
            mapped.first_parameter.wrapping_add(param_base)
        };
        dst.signatures.add(mapped)?;
    }
    Ok(sig_base)
}

#[derive(Clone, Copy)]
struct WinRecord {
    src_id: SymbolId,
    dst_id: SymbolId,
    raw_tls_for: SymbolId,
}

struct DstState {
    ext_by_linker: HashMap<NameId, SymbolId>,
    in_order: Vec<bool>,
    asm_fns: HashSet<SymbolId>,
    asm_tpl_names: HashSet<NameId>,
    role_owners: [SymbolId; kSymbolRoleCount as usize],
    tls_owners: HashMap<SymbolId, SymbolId>,
    dst_sig_overrides: Vec<(SymbolId, SignatureId)>,
}

impl DstState {
    fn of(dst: &Program) -> Self {
        let count = dst.symbols.len();
        let mut ext_by_linker = HashMap::with_capacity(count);
        let mut in_order = vec![false; count];
        for &id in &dst.order {
            if (id as usize) < count {
                in_order[id as usize] = true;
            }
        }
        let mut asm_fns = HashSet::new();
        let mut asm_tpl_names = HashSet::new();
        if let Some(module) = dst.assembly.get() {
            for af in &module.functions {
                asm_fns.insert(af.symbol);
            }
            for tpl in &module.templates {
                asm_tpl_names.insert(tpl.name);
            }
        }
        let mut role_owners = [kNoId; kSymbolRoleCount as usize];
        let mut tls_owners = HashMap::new();
        for (idx, sym) in dst.symbols.iter().enumerate() {
            let id = idx as SymbolId;
            if sym.kind == SymbolKind::Unresolved {
                continue;
            }
            let role = sym.metadata.facts.role;
            if is_singleton_role(role) && (role.0 as usize) < role_owners.len() {
                role_owners[role.0 as usize] = id;
            }
            if sym.metadata.tls_for != kNoId {
                tls_owners.insert(sym.metadata.tls_for, id);
            }
            if sym.metadata.facts.binding != SBM_INTERNAL {
                let eff = if sym.metadata.object != 0 {
                    sym.metadata.object
                } else {
                    sym.name
                };
                ext_by_linker.insert(eff, id);
            }
        }
        Self {
            ext_by_linker,
            in_order,
            asm_fns,
            asm_tpl_names,
            role_owners,
            tls_owners,
            dst_sig_overrides: Vec::new(),
        }
    }

    fn claim_role(&mut self, dst_id: SymbolId, role: SymbolRole) -> Result<SymbolRole, MergeError> {
        if !is_singleton_role(role) {
            return Ok(role);
        }
        let slot = role.0 as usize;
        let owner = self.role_owners[slot];
        if owner == kNoId || owner == dst_id {
            self.role_owners[slot] = dst_id;
            Ok(role)
        } else if role == SR_ENTRY {
            Err(MergeError("duplicate entry-role function in LTO".into()))
        } else {
            Ok(SR_NONE)
        }
    }
}

fn map_location(
    dst: &mut Program,
    names: &mut NameMapper<'_>,
    mut loc: DebugLocation,
) -> Result<DebugLocation, BadAlloc> {
    loc.file = names.map(dst, loc.file)?;
    loc.scope = 0;
    Ok(loc)
}

fn map_metadata(
    dst: &mut Program,
    names: &mut NameMapper<'_>,
    state: &mut DstState,
    dst_id: SymbolId,
    mut meta: SymbolMetadata,
    linker_name: Option<NameId>,
) -> Result<SymbolMetadata, MergeError> {
    meta.object = names.map(dst, meta.object)?;
    if let Some(linker_name) = linker_name
        && meta.object == 0
        && dst.symbols[dst_id as usize].name != linker_name
    {
        meta.object = linker_name;
    }
    meta.section = names.map(dst, meta.section)?;
    meta.tls_for = kNoId;
    meta.facts.role = state.claim_role(dst_id, meta.facts.role)?;
    Ok(meta)
}

fn alloc_fresh_symbol(
    dst: &mut Program,
    names: &mut NameMapper<'_>,
    state: &mut DstState,
    (unit_index, src_id): (u32, SymbolId),
    src: &Program,
    sig_base: u32,
    linker_name: Option<NameId>,
) -> Result<SymbolId, MergeError> {
    let src_sym = &src.symbols[src_id as usize];
    let orig_name = names.map(dst, src_sym.name)?;
    let lowir_name = if dst.find_symbol(orig_name) == kNoId {
        orig_name
    } else {
        names.disambiguated(dst, unit_index, src_id, src_sym.name)?
    };
    let dst_id = dst.symbol_for(lowir_name)?;
    if (dst_id as usize) >= state.in_order.len() {
        state.in_order.resize(dst_id as usize + 1, false);
    }
    let meta = map_metadata(dst, names, state, dst_id, src_sym.metadata, linker_name)?;
    if is_function_kind(src_sym.kind) {
        let src_fn = &src.functions[src_sym.detail as usize];
        let sig = if src_fn.signature == kNoId {
            kNoId
        } else {
            src_fn.signature.wrapping_add(sig_base)
        };
        let loc = map_location(dst, names, src_fn.location)?;
        let detail = dst.functions.len() as u32;
        dst.functions.push(Function {
            signature: sig,
            location: loc,
            body: Default::default(),
        });
        let sym = &mut dst.symbols[dst_id as usize];
        sym.kind = src_sym.kind;
        sym.detail = detail;
        sym.metadata = meta;
    } else {
        let detail = dst.globals.len() as u32;
        dst.globals.add(src.globals[src_sym.detail as usize])?;
        let sym = &mut dst.symbols[dst_id as usize];
        sym.kind = src_sym.kind;
        sym.detail = detail;
        sym.metadata = meta;
    }
    Ok(dst_id)
}

#[allow(clippy::too_many_arguments)]
fn resolve_external(
    dst: &mut Program,
    src: &Program,
    names: &mut NameMapper<'_>,
    state: &mut DstState,
    (unit_index, src_id): (u32, SymbolId),
    sig_base: u32,
    src_has_asm_fn: bool,
    src_sig_overrides: &mut [Option<SignatureId>],
    wins: &mut Vec<WinRecord>,
) -> Result<SymbolId, MergeError> {
    let src_sym = &src.symbols[src_id as usize];
    let raw_eff = if src_sym.metadata.object != 0 {
        src_sym.metadata.object
    } else {
        src_sym.name
    };
    let linker_name = names.map(dst, raw_eff)?;
    let Some(&dst_id) = state.ext_by_linker.get(&linker_name) else {
        let dst_id = alloc_fresh_symbol(
            dst,
            names,
            state,
            (unit_index, src_id),
            src,
            sig_base,
            Some(linker_name),
        )?;
        state.ext_by_linker.insert(linker_name, dst_id);
        wins.push(WinRecord {
            src_id,
            dst_id,
            raw_tls_for: src_sym.metadata.tls_for,
        });
        return Ok(dst_id);
    };

    let dst_kind = dst.symbols[dst_id as usize].kind;
    if is_function_kind(dst_kind) != is_function_kind(src_sym.kind) {
        let spelled = String::from_utf8_lossy(dst.spelling_bytes(linker_name));
        return Err(MergeError(format!(
            "incompatible function/global symbol `{spelled}` across units"
        )));
    }

    let dst_defined = matches!(
        dst_kind,
        SymbolKind::FunctionDefinition | SymbolKind::GlobalDefinition
    ) || state.asm_fns.contains(&dst_id);
    let src_defined = matches!(
        src_sym.kind,
        SymbolKind::FunctionDefinition | SymbolKind::GlobalDefinition
    ) || src_has_asm_fn;

    if !dst_defined && !src_defined {
        return merge_decl_decl(
            dst,
            src,
            state,
            (src_id, dst_id, linker_name),
            sig_base,
            src_sig_overrides,
        );
    }

    let src_wins = match (dst_defined, src_defined) {
        (false, true) => true,
        (true, false) => false,
        (true, true) => {
            let dst_weak = dst.symbols[dst_id as usize].metadata.facts.binding == SBM_WEAK;
            let src_weak = src_sym.metadata.facts.binding == SBM_WEAK;
            if !dst_weak && !src_weak {
                let spelled = String::from_utf8_lossy(dst.spelling_bytes(linker_name));
                return Err(MergeError(format!(
                    "duplicate strong definition of `{spelled}`"
                )));
            }
            dst_weak && !src_weak
        }
        (false, false) => unreachable!(),
    };

    if src_wins {
        apply_winning_src(
            dst,
            src,
            names,
            state,
            (src_id, dst_id, linker_name),
            sig_base,
            wins,
        )
    } else {
        record_losing_src(
            dst,
            src,
            (src_id, dst_id, linker_name),
            sig_base,
            src_sig_overrides,
        )
    }
}

fn incompatible_convention_error(dst: &Program, linker_name: NameId) -> MergeError {
    let spelled = String::from_utf8_lossy(dst.spelling_bytes(linker_name));
    MergeError(format!(
        "incompatible calling convention for `{spelled}` across units"
    ))
}

fn merge_decl_decl(
    dst: &mut Program,
    src: &Program,
    state: &mut DstState,
    (src_id, dst_id, linker_name): (SymbolId, SymbolId, NameId),
    sig_base: u32,
    src_sig_overrides: &mut [Option<SignatureId>],
) -> Result<SymbolId, MergeError> {
    let src_sym = &src.symbols[src_id as usize];
    if is_function_kind(src_sym.kind) {
        let dst_detail = dst.symbols[dst_id as usize].detail as usize;
        let dst_sig = dst.functions[dst_detail].signature;
        let raw_src_sig = src.functions[src_sym.detail as usize].signature;
        let src_sig = if raw_src_sig == kNoId {
            kNoId
        } else {
            raw_src_sig.wrapping_add(sig_base)
        };
        if dst_sig == kNoId && src_sig != kNoId {
            dst.functions[dst_detail].signature = src_sig;
        } else if dst_sig != kNoId
            && src_sig != kNoId
            && !same_call_signature(dst, dst_sig, src_sig)
        {
            if same_convention(dst, dst_sig, src_sig) {
                src_sig_overrides[src_id as usize] = Some(src_sig);
            } else {
                return Err(incompatible_convention_error(dst, linker_name));
            }
        }
        let dst_role = dst.symbols[dst_id as usize].metadata.facts.role;
        let src_role = src_sym.metadata.facts.role;
        let query = matches!(src_role, SR_CPU_QUERY | SR_XSTATE_QUERY);
        if dst_role == SR_NONE
            && src_role != SR_NONE
            && (!query || same_call_signature(dst, dst.functions[dst_detail].signature, src_sig))
        {
            let claimed = state.claim_role(dst_id, src_role)?;
            dst.symbols[dst_id as usize].metadata.facts.role = claimed;
        }
    } else {
        let dst_detail = dst.symbols[dst_id as usize].detail as usize;
        let src_g = &src.globals[src_sym.detail as usize];
        if !dst.globals[dst_detail].typed && src_g.typed {
            dst.globals[dst_detail].typed = true;
            dst.globals[dst_detail].r#type = src_g.r#type;
        }
    }
    let dst_facts = &mut dst.symbols[dst_id as usize].metadata.facts;
    if dst_facts.binding == SBM_WEAK && src_sym.metadata.facts.binding != SBM_WEAK {
        dst_facts.binding = src_sym.metadata.facts.binding;
    }
    Ok(dst_id)
}

fn apply_winning_src(
    dst: &mut Program,
    src: &Program,
    names: &mut NameMapper<'_>,
    state: &mut DstState,
    (src_id, dst_id, linker_name): (SymbolId, SymbolId, NameId),
    sig_base: u32,
    wins: &mut Vec<WinRecord>,
) -> Result<SymbolId, MergeError> {
    let src_sym = &src.symbols[src_id as usize];
    if is_function_kind(src_sym.kind) {
        let dst_detail = dst.symbols[dst_id as usize].detail as usize;
        let old_sig = dst.functions[dst_detail].signature;
        let src_fn = &src.functions[src_sym.detail as usize];
        let new_sig = if src_fn.signature == kNoId {
            kNoId
        } else {
            src_fn.signature.wrapping_add(sig_base)
        };
        if old_sig != kNoId && new_sig != kNoId && !same_call_signature(dst, old_sig, new_sig) {
            if same_convention(dst, old_sig, new_sig) {
                state.dst_sig_overrides.push((dst_id, old_sig));
            } else {
                return Err(incompatible_convention_error(dst, linker_name));
            }
        }
        if state.asm_fns.remove(&dst_id)
            && let Some(module) = dst.assembly.get_mut()
        {
            module.functions.retain(|af| af.symbol != dst_id);
        }
        let loc = map_location(dst, names, src_fn.location)?;
        dst.functions[dst_detail].signature = new_sig;
        dst.functions[dst_detail].location = loc;
        dst.functions[dst_detail].body.reset(None);
    }
    let old_role = dst.symbols[dst_id as usize].metadata.facts.role;
    if is_singleton_role(old_role) && state.role_owners[old_role.0 as usize] == dst_id {
        state.role_owners[old_role.0 as usize] = kNoId;
    }
    let old_tls = dst.symbols[dst_id as usize].metadata.tls_for;
    if old_tls != kNoId && state.tls_owners.get(&old_tls) == Some(&dst_id) {
        state.tls_owners.remove(&old_tls);
    }
    let meta = map_metadata(
        dst,
        names,
        state,
        dst_id,
        src_sym.metadata,
        Some(linker_name),
    )?;
    dst.symbols[dst_id as usize].kind = src_sym.kind;
    dst.symbols[dst_id as usize].metadata = meta;
    wins.push(WinRecord {
        src_id,
        dst_id,
        raw_tls_for: src_sym.metadata.tls_for,
    });
    Ok(dst_id)
}

fn record_losing_src(
    dst: &Program,
    src: &Program,
    (src_id, dst_id, linker_name): (SymbolId, SymbolId, NameId),
    sig_base: u32,
    src_sig_overrides: &mut [Option<SignatureId>],
) -> Result<SymbolId, MergeError> {
    let src_sym = &src.symbols[src_id as usize];
    if is_function_kind(src_sym.kind) {
        let dst_detail = dst.symbols[dst_id as usize].detail as usize;
        let dst_sig = dst.functions[dst_detail].signature;
        let raw_src_sig = src.functions[src_sym.detail as usize].signature;
        let src_sig = if raw_src_sig == kNoId {
            kNoId
        } else {
            raw_src_sig.wrapping_add(sig_base)
        };
        if dst_sig != kNoId && src_sig != kNoId && !same_call_signature(dst, dst_sig, src_sig) {
            if same_convention(dst, dst_sig, src_sig) {
                src_sig_overrides[src_id as usize] = Some(src_sig);
            } else {
                return Err(incompatible_convention_error(dst, linker_name));
            }
        }
    }
    Ok(dst_id)
}

fn patch_existing_dst_calls(
    dst: &mut Program,
    existing_fn_count: usize,
    overrides: &[(SymbolId, SignatureId)],
) {
    if overrides.is_empty() {
        return;
    }
    let map: HashMap<SymbolId, SignatureId> = overrides.iter().copied().collect();
    for func in &mut dst.functions[..existing_fn_count] {
        let Some(body) = func.body.get_mut() else {
            continue;
        };
        for inst in &mut body.instructions {
            if inst.op == Opcode::Call
                && (inst.flags & IF_SIGNATURE.0) == 0
                && inst.ops[0].is(ValueKind::Symbol)
                && let Some(&sig) = map.get(&inst.ops[0].index)
            {
                inst.flags |= IF_SIGNATURE.0;
                inst.immediate = i64::from(sig);
            }
        }
    }
}

fn remap_body(
    dst: &mut Program,
    names: &mut NameMapper<'_>,
    body: &mut FunctionBody,
    sym_map: &[SymbolId],
    src_sig_overrides: &[Option<SignatureId>],
    sig_base: u32,
    asm_tpl_base: u32,
) -> Result<(), BadAlloc> {
    for temp in &mut body.temps {
        temp.name = names.map(dst, temp.name)?;
    }
    for slot in &mut body.slots {
        slot.name = names.map(dst, slot.name)?;
    }
    for block in &mut body.blocks {
        block.name = names.map(dst, block.name)?;
    }
    for loc in &mut body.locations {
        *loc = map_location(dst, names, *loc)?;
    }
    for inst in &mut body.instructions {
        if inst.op == Opcode::Call
            && (inst.flags & IF_SIGNATURE.0) == 0
            && inst.ops[0].is(ValueKind::Symbol)
            && let Some(override_sig) = src_sig_overrides[inst.ops[0].index as usize]
        {
            inst.flags |= IF_SIGNATURE.0;
            inst.immediate = i64::from(override_sig);
        } else if (inst.flags & IF_SIGNATURE.0) != 0 {
            inst.immediate = i64::from((inst.immediate as u32).wrapping_add(sig_base));
        }
        if inst.op == Opcode::Asm {
            inst.immediate = inst.immediate.wrapping_add(i64::from(asm_tpl_base));
        }
        for op in &mut inst.ops {
            if op.kind == ValueKind::Symbol {
                op.index = sym_map[op.index as usize];
            }
        }
    }
    for op in &mut body.operands {
        if op.kind == ValueKind::Symbol {
            op.index = sym_map[op.index as usize];
        }
    }
    for label in &mut body.code_labels {
        label.symbol = sym_map[label.symbol as usize];
    }
    Ok(())
}

fn install_wins(
    dst: &mut Program,
    src: &mut Program,
    names: &mut NameMapper<'_>,
    state: &mut DstState,
    wins: &[WinRecord],
    sym_map: &[SymbolId],
    (src_sig_overrides, sig_base, asm_tpl_base): (&[Option<SignatureId>], u32, u32),
) -> Result<(), MergeError> {
    for win in wins {
        if win.raw_tls_for == kNoId {
            continue;
        }
        let target_id = sym_map[win.raw_tls_for as usize];
        let target = &dst.symbols[target_id as usize];
        if is_function_kind(dst.symbols[win.dst_id as usize].kind)
            && is_global_kind(target.kind)
            && target.metadata.facts.storage == GSM_THREAD_LOCAL
            && !state.tls_owners.contains_key(&target_id)
        {
            state.tls_owners.insert(target_id, win.dst_id);
            dst.symbols[win.dst_id as usize].metadata.tls_for = target_id;
        }
    }
    for win in wins {
        let src_sym = src.symbols[win.src_id as usize];
        if src_sym.kind == SymbolKind::FunctionDefinition {
            let mut body_owner = std::mem::take(&mut src.functions[src_sym.detail as usize].body);
            if let Some(body) = body_owner.get_mut() {
                remap_body(
                    dst,
                    names,
                    body,
                    sym_map,
                    src_sig_overrides,
                    sig_base,
                    asm_tpl_base,
                )?;
            }
            let dst_detail = dst.symbols[win.dst_id as usize].detail as usize;
            dst.functions[dst_detail].body = body_owner;
        } else if is_global_kind(src_sym.kind) {
            let mut global = src.globals[src_sym.detail as usize];
            if global.init == GlobalInit::Address {
                global.address = sym_map[global.address as usize];
            } else if global.init == GlobalInit::Data {
                let first = dst.data_items.len() as u32;
                let src_first = global.first_item as usize;
                for i in 0..global.item_count as usize {
                    let mut item = src.data_items[src_first + i];
                    if item.has_address() {
                        item.address = sym_map[item.address as usize];
                    }
                    dst.data_items.add(item)?;
                }
                global.first_item = first;
            }
            let dst_detail = dst.symbols[win.dst_id as usize].detail as usize;
            dst.globals[dst_detail] = global;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn merge_assembly(
    dst: &mut Program,
    src_mod: &mut AssemblyModule,
    mut src_asm_fns: Vec<Option<AssemblyFunction>>,
    wins: &[WinRecord],
    names: &mut NameMapper<'_>,
    state: &mut DstState,
    sym_map: &[SymbolId],
    (unit_index, sig_base, asm_tpl_base): (u32, u32, u32),
    src_sig_overrides: &[Option<SignatureId>],
) -> Result<(), MergeError> {
    if dst.assembly.is_null() {
        dst.assembly.reset(Some(Owned::try_new_with(|| {
            Ok::<_, BadAlloc>(AssemblyModule::default())
        })?));
    }

    let mut mapped_tpl_locs = Vec::with_capacity(src_mod.templates.len());
    let mut new_tpl_names = Vec::with_capacity(src_mod.templates.len());
    for (idx, tpl) in src_mod.templates.iter().enumerate() {
        mapped_tpl_locs.push(map_location(dst, names, tpl.location)?);
        let new_id = asm_tpl_base.wrapping_add(idx as u32);
        let mut label = decimal::unsigned(u64::from(new_id))?;
        label.insert_prefix(b"_cppgm_asm.")?;
        let mut name_id = dst.intern_name(label.as_bytes())?;
        if state.asm_tpl_names.contains(&name_id) {
            let fallback = format!("_cppgm_asm.lto.{unit_index}.{new_id}");
            name_id = dst.intern_name(fallback.as_bytes())?;
        }
        state.asm_tpl_names.insert(name_id);
        new_tpl_names.push(name_id);
    }

    {
        let dst_mod = dst.assembly.get_mut().expect("assembly module");
        let text_base = dst_mod.text.len() as u32;
        dst_mod.text.append(src_mod.text.as_bytes())?;
        let reg_base = dst_mod.registers.len() as u32;
        dst_mod.registers.extend_from_slice(&src_mod.registers);
        let clobber_base = dst_mod.clobbers.len() as u32;
        dst_mod.clobbers.extend_from_slice(&src_mod.clobbers);
        let imm_base = dst_mod.immediates.len() as u32;
        dst_mod.immediates.extend_from_slice(&src_mod.immediates);
        let group_base = dst_mod.groups.len() as u32;
        for mut group in src_mod.groups.iter().copied() {
            group.first_register = group.first_register.wrapping_add(reg_base);
            dst_mod.groups.push(group);
        }
        let alt_base = dst_mod.alternatives.len() as u32;
        for mut alt in src_mod.alternatives.iter().copied() {
            alt.first_group = alt.first_group.wrapping_add(group_base);
            alt.first_immediate = alt.first_immediate.wrapping_add(imm_base);
            dst_mod.alternatives.push(alt);
        }
        let op_base = dst_mod.operands.len() as u32;
        for mut op in src_mod.operands.iter().copied() {
            op.base_.first_alternative = op.base_.first_alternative.wrapping_add(alt_base);
            dst_mod.operands.push(op);
        }
        let piece_base = dst_mod.pieces.len() as u32;
        for mut piece in src_mod.pieces.iter().copied() {
            if piece.kind == PieceKind::Text {
                piece.first = piece.first.wrapping_add(text_base);
            }
            dst_mod.pieces.push(piece);
        }
        let asm_global_base = dst_mod.globals.len() as u32;
        for (idx, mut tpl) in src_mod.templates.iter().copied().enumerate() {
            tpl.base_.first_operand = tpl.base_.first_operand.wrapping_add(op_base);
            tpl.base_.first_piece = tpl.base_.first_piece.wrapping_add(piece_base);
            tpl.base_.first_clobber = tpl.base_.first_clobber.wrapping_add(clobber_base);
            if tpl.base_.environment != 0 {
                tpl.base_.environment = tpl.base_.environment.wrapping_add(asm_global_base);
            }
            tpl.name = new_tpl_names[idx];
            tpl.location = mapped_tpl_locs[idx];
            dst_mod.templates.push(tpl);
        }
        for mut global in std::mem::take(&mut src_mod.globals) {
            global.definition = global.definition.wrapping_add(asm_tpl_base);
            for arg in &mut global.arguments {
                if arg.kind == ValueKind::Symbol {
                    arg.index = sym_map[arg.index as usize];
                }
            }
            dst_mod.globals.push(global);
        }
    }

    let mut ready_fns = Vec::new();
    for win in wins {
        let Some(mut af) = src_asm_fns
            .get_mut(win.src_id as usize)
            .and_then(Option::take)
        else {
            continue;
        };
        af.symbol = win.dst_id;
        if let Some(body) = af.body.get_mut() {
            remap_body(
                dst,
                names,
                body,
                sym_map,
                src_sig_overrides,
                sig_base,
                asm_tpl_base,
            )?;
        }
        state.asm_fns.insert(win.dst_id);
        ready_fns.push(af);
    }
    if !ready_fns.is_empty() {
        dst.assembly
            .get_mut()
            .expect("assembly module")
            .functions
            .extend(ready_fns);
    }
    Ok(())
}

fn merge_auxiliary_tables(
    dst: &mut Program,
    src: &Program,
    names: &mut NameMapper<'_>,
    state: &DstState,
    sym_map: &[SymbolId],
) -> Result<(), BadAlloc> {
    if !dst.aliases.is_empty() || !src.aliases.is_empty() {
        let mut seen_aliases: HashSet<NameId> = dst.aliases.iter().map(|a| a.object).collect();
        for alias in &src.aliases {
            let object = names.map(dst, alias.object)?;
            let target = sym_map[alias.target as usize];
            if object == 0 || !seen_aliases.insert(object) {
                continue;
            }
            if let Some(&existing) = state.ext_by_linker.get(&object)
                && matches!(
                    dst.symbols[existing as usize].kind,
                    SymbolKind::FunctionDefinition | SymbolKind::GlobalDefinition
                )
            {
                continue;
            }
            dst.aliases.push(ObjectAlias { object, target });
        }
        dst.aliases.retain(|alias| {
            state.ext_by_linker.get(&alias.object).is_none_or(|&id| {
                !matches!(
                    dst.symbols[id as usize].kind,
                    SymbolKind::FunctionDefinition | SymbolKind::GlobalDefinition
                )
            })
        });
    }

    if !dst.function_bindings.is_empty() || !src.function_bindings.is_empty() {
        let mut all_bindings = std::mem::take(&mut dst.function_bindings);
        for binding in &src.function_bindings {
            all_bindings.push(FunctionBinding {
                symbol: sym_map[binding.symbol as usize],
                module: names.map(dst, binding.module)?,
                name: names.map(dst, binding.name)?,
                imported: binding.imported,
            });
        }
        let mut seen_imports = HashSet::new();
        let mut seen_exports = HashSet::new();
        for binding in all_bindings {
            let kind = dst.symbols[binding.symbol as usize].kind;
            if binding.imported {
                if kind == SymbolKind::FunctionDeclaration && seen_imports.insert(binding.symbol) {
                    dst.function_bindings.push(binding);
                }
            } else if is_function_kind(kind) && seen_exports.insert(binding.name) {
                dst.function_bindings.push(binding);
            }
        }
    }

    if !dst.equivalent_entries.is_empty() || !src.equivalent_entries.is_empty() {
        let mut raw_entries = std::mem::take(&mut dst.equivalent_entries);
        for entry in &src.equivalent_entries {
            raw_entries.push(EquivalentEntry {
                symbol: sym_map[entry.symbol as usize],
                target: sym_map[entry.target as usize],
            });
        }
        let mut seen_entry_syms = HashSet::new();
        let mut seen_targets = HashSet::new();
        let mut valid_entries = Vec::with_capacity(raw_entries.len());
        for entry in raw_entries {
            let (s, t) = (entry.symbol, entry.target);
            if s == t
                || !state.in_order.get(s as usize).copied().unwrap_or(false)
                || !state.in_order.get(t as usize).copied().unwrap_or(false)
                || seen_entry_syms.contains(&s)
                || seen_targets.contains(&s)
                || seen_entry_syms.contains(&t)
            {
                continue;
            }
            let sf = dst.symbols[s as usize].metadata.facts.flags;
            let tf = dst.symbols[t as usize].metadata.facts.flags;
            if ((sf | tf) & SF_REPLACEABLE.0) != 0 || !dst.same_entry_abi(s, t) {
                continue;
            }
            seen_entry_syms.insert(s);
            seen_targets.insert(t);
            valid_entries.push(entry);
        }
        dst.equivalent_entries = valid_entries;
    }
    Ok(())
}

/// Reusable cross-unit LowIR merger that maintains destination symbol indexes
/// across multiple [`ProgramMerger::merge`] calls without rescanning `dst`.
pub struct ProgramMerger<'a> {
    dst: &'a mut Program,
    state: DstState,
}

impl<'a> ProgramMerger<'a> {
    /// Creates a merger indexing `dst`'s initial symbols, assembly items and
    /// singleton roles once.
    pub fn new(dst: &'a mut Program) -> Self {
        let state = DstState::of(dst);
        Self { dst, state }
    }

    /// Merges `src` into `dst` as compilation unit `unit_index`, resolving
    /// external symbols by effective linker name while keeping `SBM_INTERNAL`
    /// symbols unit-private and moving `FunctionBody` allocations without
    /// cloning.
    ///
    /// Returns the `dst` [`SymbolId`] corresponding to each `src` [`SymbolId`].
    pub fn merge(
        &mut self,
        mut src: Program,
        unit_index: u32,
    ) -> Result<Vec<SymbolId>, MergeError> {
        let dst = &mut *self.dst;
        let state = &mut self.state;
        state.dst_sig_overrides.clear();

        if !dst.jump_thunks.is_empty() || !src.jump_thunks.is_empty() {
            return Err(MergeError(
                "cannot merge LowIR programs with pre-populated jump thunks".into(),
            ));
        }

        let dst_empty = dst.symbols.is_empty() && dst.assembly.is_null() && !dst.explicit_target;
        if dst_empty {
            dst.target = src.target;
            dst.exception_abi = src.exception_abi;
        } else if dst.target != src.target || dst.exception_abi != src.exception_abi {
            return Err(MergeError("incompatible LowIR target profiles".into()));
        }
        dst.explicit_target |= src.explicit_target;
        dst.deferred_constant_probes |= src.deferred_constant_probes;

        dst.forward_boundaries.clear();
        dst.forward_globals.clear();
        dst.allocation_functions.clear();
        dst.unkept_parameters.clear();
        dst.function_writes.clear();
        dst.read_only_functions.clear();

        let asm_tpl_base = if src.assembly.is_null() {
            0
        } else {
            dst.assembly
                .get()
                .map_or(0, |module| module.templates.len() as u32)
        };

        let existing_fn_count = dst.functions.len();
        let mut src_asm_fns: Vec<Option<AssemblyFunction>> =
            (0..src.symbols.len()).map(|_| None).collect();
        if let Some(src_mod) = src.assembly.get_mut() {
            for af in std::mem::take(&mut src_mod.functions) {
                let idx = af.symbol as usize;
                if idx < src_asm_fns.len() {
                    src_asm_fns[idx] = Some(af);
                }
            }
        }

        // Move `src.names` out once so a single `NameMapper` cache serves
        // signatures, symbol resolution, function bodies, assembly and
        // auxiliary tables while `src` is mutated freely.
        let src_names = std::mem::replace(
            &mut src.names,
            NameTable::new_owned().map_err(MergeError::from)?,
        );
        let mut names = NameMapper::new(&src_names);

        let sig_base = copy_signatures(dst, &src, &mut names)?;
        let mut sym_map = vec![kNoId; src.symbols.len()];
        let mut src_sig_overrides = vec![None; src.symbols.len()];
        let mut wins = Vec::with_capacity(src.symbols.len());

        for src_idx in 0..src.symbols.len() {
            let src_id = src_idx as SymbolId;
            let src_sym = &src.symbols[src_idx];
            if src_sym.kind == SymbolKind::Unresolved {
                return Err(MergeError("unresolved symbol in source program".into()));
            }
            let dst_id = if src_sym.metadata.facts.binding == SBM_INTERNAL {
                let dst_id = alloc_fresh_symbol(
                    dst,
                    &mut names,
                    state,
                    (unit_index, src_id),
                    &src,
                    sig_base,
                    None,
                )?;
                wins.push(WinRecord {
                    src_id,
                    dst_id,
                    raw_tls_for: src_sym.metadata.tls_for,
                });
                dst_id
            } else {
                resolve_external(
                    dst,
                    &src,
                    &mut names,
                    state,
                    (unit_index, src_id),
                    sig_base,
                    src_asm_fns[src_idx].is_some(),
                    &mut src_sig_overrides,
                    &mut wins,
                )?
            };
            sym_map[src_idx] = dst_id;
        }

        patch_existing_dst_calls(dst, existing_fn_count, &state.dst_sig_overrides);
        state.dst_sig_overrides.clear();

        for &src_id in &src.order {
            let dst_id = sym_map[src_id as usize];
            if dst_id != kNoId {
                if (dst_id as usize) >= state.in_order.len() {
                    state.in_order.resize(dst_id as usize + 1, false);
                }
                if !state.in_order[dst_id as usize] {
                    dst.order.push(dst_id);
                    state.in_order[dst_id as usize] = true;
                }
            }
        }

        install_wins(
            dst,
            &mut src,
            &mut names,
            state,
            &wins,
            &sym_map,
            (&src_sig_overrides, sig_base, asm_tpl_base),
        )?;

        if let Some(src_mod) = src.assembly.get_mut() {
            merge_assembly(
                dst,
                src_mod,
                src_asm_fns,
                &wins,
                &mut names,
                state,
                &sym_map,
                (unit_index, sig_base, asm_tpl_base),
                &src_sig_overrides,
            )?;
        }

        merge_auxiliary_tables(dst, &src, &mut names, state, &sym_map)?;

        if let Ok(mut offsets) = dst.data_item_offsets.lock() {
            offsets.clear();
        }

        Ok(sym_map)
    }
}

/// Merges `src` into `dst` as compilation unit `unit_index`, resolving external
/// symbols by effective linker name while keeping `SBM_INTERNAL` symbols
/// unit-private and moving `FunctionBody` allocations without cloning.
///
/// Returns the `dst` [`SymbolId`] corresponding to each `src` [`SymbolId`].
pub fn merge_program(
    dst: &mut Program,
    src: Program,
    unit_index: u32,
) -> Result<Vec<SymbolId>, MergeError> {
    ProgramMerger::new(dst).merge(src, unit_index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::byte_string::ByteString;
    use crate::compat::threads::Threads;
    use crate::lowir_text_reader_cpp::read_program_text;
    use crate::lowir_text_writer_h::write_program;
    use crate::lowir_validator_h::{Diagnostic, describe, validate_constructed_program_on_threads};

    fn parse_unit(source: &str, name: &str) -> Program {
        let mut program = Program::new().expect("program");
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).expect("text");
        let source_name = ByteString::from_bytes(name.as_bytes()).expect("name");
        let ok = read_program_text(&mut program, &text, &source_name, &mut error);
        let msg = String::from_utf8_lossy(error.as_bytes());
        assert!(matches!(ok, Ok(true)), "parse failed for {name}: {msg}");
        program
    }

    fn assert_valid(program: &Program) {
        for count in [1, 2, 8] {
            let mut diag = Diagnostic::default();
            let valid = validate_constructed_program_on_threads(
                program,
                &mut diag,
                true,
                Threads::exactly(count),
            )
            .expect("validator");
            if !valid {
                let text = describe(program, &diag).expect("describe");
                panic!(
                    "merged program invalid on {count} threads: {} (inst {})",
                    String::from_utf8_lossy(text.as_bytes()),
                    diag.inst
                );
            }
        }
        let mut serialized = ByteString::new();
        write_program(program, &mut serialized).expect("write_program");
        let mut roundtrip = Program::new().expect("roundtrip");
        let mut error = ByteString::new();
        let name = ByteString::from_bytes(b"merged.lowir").expect("name");
        let ok = read_program_text(&mut roundtrip, &serialized, &name, &mut error);
        assert!(
            matches!(ok, Ok(true)),
            "roundtrip parse failed: {}\n---\n{}",
            String::from_utf8_lossy(error.as_bytes()),
            String::from_utf8_lossy(serialized.as_bytes())
        );
    }

    #[test]
    fn internal_symbols_stay_private_and_disambiguate_collisions() {
        let u0 = parse_unit(
            "global @table readonly : obj<4x4> [binding=internal] = { i32 10 }\n\
             function @helper() -> i32 [binding=internal] {\n\
               block ^entry:\n\
                 %p = addr @table\n\
                 %v = load i32 %p\n\
                 return i32 %v\n\
             }\n\
             declare function @api() -> i32\n\
             function @main() -> i32 [role=entry] {\n\
               block ^entry:\n\
                 %a = call i32 @helper()\n\
                 %b = call i32 @api()\n\
                 %s = binary add i32 %a, %b\n\
                 return i32 %s\n\
             }\n",
            "u0.lowir",
        );
        let u1 = parse_unit(
            "global @table readonly : obj<4x4> [binding=internal] = { i32 32 }\n\
             function @helper() -> i32 [binding=internal] {\n\
               block ^entry:\n\
                 %p = addr @table\n\
                 %v = load i32 %p\n\
                 return i32 %v\n\
             }\n\
             function @api() -> i32 {\n\
               block ^entry:\n\
                 %x = call i32 @helper()\n\
                 return i32 %x\n\
             }\n",
            "u1.lowir",
        );
        let mut merged = u0;
        let map = merge_program(&mut merged, u1, 1).expect("merge");
        assert_valid(&merged);

        let helpers: Vec<_> = merged
            .symbols
            .iter()
            .filter(|s| {
                s.kind == SymbolKind::FunctionDefinition && s.metadata.facts.binding == SBM_INTERNAL
            })
            .collect();
        assert_eq!(helpers.len(), 2);
        let names: Vec<_> = helpers
            .iter()
            .map(|s| String::from_utf8_lossy(merged.spelling_bytes(s.name)).into_owned())
            .collect();
        assert_eq!(names[0], "helper");
        assert!(names[1].starts_with("_urc_lto.1."), "{names:?}");
        assert!(map.iter().all(|&id| (id as usize) < merged.symbols.len()));
    }

    #[test]
    fn external_resolution_object_names_and_weak_strong_precedence() {
        let mut dst = parse_unit(
            "declare function @rg.f.0() -> i32 [object=\"real$fn\"]\n\
             function @weak_keep() -> i32 [binding=weak] {\n\
               block ^entry:\n\
                 return i32 1\n\
             }\n\
             function @weak_upgraded() -> i32 [binding=weak] {\n\
               block ^entry:\n\
                 return i32 2\n\
             }\n\
             function @strong_keep() -> i32 {\n\
               block ^entry:\n\
                 return i32 3\n\
             }\n",
            "dst.lowir",
        );
        let src = parse_unit(
            "function @rg.f.9() -> i32 [object=\"real$fn\"] {\n\
               block ^entry:\n\
                 return i32 99\n\
             }\n\
             function @weak_keep() -> i32 [binding=weak] {\n\
               block ^entry:\n\
                 return i32 11\n\
             }\n\
             function @weak_upgraded() -> i32 {\n\
               block ^entry:\n\
                 return i32 22\n\
             }\n\
             function @strong_keep() -> i32 [binding=weak] {\n\
               block ^entry:\n\
                 return i32 33\n\
             }\n\
             declare function @strong_keep_decl_unused() -> i32\n",
            "src.lowir",
        );
        merge_program(&mut dst, src, 1).expect("merge");
        assert_valid(&dst);

        let ret_lit = |prog: &Program, linker: &[u8]| -> u64 {
            let sym = prog
                .symbols
                .iter()
                .find(|s| {
                    let eff = if s.metadata.object != 0 {
                        s.metadata.object
                    } else {
                        s.name
                    };
                    prog.spelling_bytes(eff) == linker
                })
                .expect("symbol");
            assert_eq!(sym.kind, SymbolKind::FunctionDefinition);
            let body = prog.functions[sym.detail as usize]
                .body
                .get()
                .expect("body");
            body.literals[body.instructions[0].ops[0].index as usize].low
        };
        assert_eq!(ret_lit(&dst, b"real$fn"), 99);
        assert_eq!(ret_lit(&dst, b"weak_keep"), 1);
        assert_eq!(ret_lit(&dst, b"weak_upgraded"), 22);
        assert_eq!(ret_lit(&dst, b"strong_keep"), 3);

        let dup = parse_unit(
            "function @strong_keep() -> i32 {\n  block ^entry:\n    return i32 7\n}\n",
            "dup.lowir",
        );
        assert!(merge_program(&mut dst, dup, 2).is_err());
    }

    #[test]
    fn ffi_signature_mismatches_stamp_if_signature_both_ways() {
        let mut dst = parse_unit(
            "declare function @ffi_a(%x : i32) -> i32\n\
             function @ffi_b(%p : ptr) -> i64 {\n\
               block ^entry:\n\
                 return i64 5\n\
             }\n\
             function @caller_dst() -> i32 {\n\
               block ^entry:\n\
                 %r = call i32 @ffi_a(1)\n\
                 return i32 %r\n\
             }\n",
            "dst.lowir",
        );
        let src = parse_unit(
            "function @ffi_a(%x : i64) -> i64 {\n\
               block ^entry:\n\
                 return i64 %x\n\
             }\n\
             declare function @ffi_b(%x : i32, %y : i32) -> i32\n\
             function @caller_src(%fp : ptr) -> i32 {\n\
               block ^entry:\n\
                 %a = call i32 @ffi_b(1, 2)\n\
                 %b = call i32 %fp(7) as (%v : i32) -> i32\n\
                 %c = binary add i32 %a, %b\n\
                 return i32 %c\n\
             }\n",
            "src.lowir",
        );
        merge_program(&mut dst, src, 1).expect("merge");
        assert_valid(&dst);
    }

    #[test]
    fn globals_assembly_code_labels_aliases_and_tls_merge_cleanly() {
        let mut dst = parse_unit(
            "assembly @_cppgm_asm.0 att readwrite 1 0 0 0 {\n\
               text \"nop\"\n\
             }\n\
             global @tls_var thread_local : i32 = 0\n\
             declare global @ext_g : obj<8x8>\n\
             function @run_dst() -> void {\n\
               block ^entry:\n\
                 asm @_cppgm_asm.0()\n\
                 return void\n\
             }\n",
            "dst.lowir",
        );
        let src = parse_unit(
            "assembly @_cppgm_asm.0 att readwrite 1 0 0 0 {\n\
               text \"pause\"\n\
             }\n\
             declare global @tls_var : i32 [storage=thread_local]\n\
             declare global @lbl : i8 [binding=internal]\n\
             global @ext_g : obj<8x8> = { ptr addr @target_fn }\n\
             global @ptr_g : ptr = addr @ext_g\n\
             declare function @naked_fn() -> void\n\
             assembly_function @naked_fn {\n\
               block ^entry:\n\
                 asm @_cppgm_asm.0()\n\
                 unreachable\n\
             }\n\
             assembly_global @_cppgm_asm.0()\n\
             function @tls_wrap() -> ptr [tls_for=@tls_var] {\n\
               block ^entry:\n\
                 %p = addr @tls_var\n\
                 return ptr %p\n\
             }\n\
             function @target_fn() -> i32 {\n\
               code_label @lbl = ^target\n\
               block ^entry:\n\
                 asm @_cppgm_asm.0()\n\
                 %l = addr @lbl\n\
                 indirect_jump %l, ^target\n\
               block ^target:\n\
                 return i32 42\n\
             }\n\
             function @same_fn() -> i32 {\n\
               block ^entry:\n\
                 return i32 42\n\
             }\n\
             alias object target_alias = @target_fn\n\
             equivalent_entry @same_fn = @target_fn\n",
            "src.lowir",
        );
        merge_program(&mut dst, src, 1).expect("merge");
        assert_valid(&dst);
        assert_eq!(dst.assembly.get().unwrap().templates.len(), 2);
        assert_eq!(dst.aliases.len(), 1);
        assert_eq!(dst.equivalent_entries.len(), 1);
    }

    #[test]
    fn wasm_bindings_drop_resolved_imports_and_deduplicate() {
        let mut dst = parse_unit(
            "target wasi 1\n\
             declare function @host_only() -> i32\n\
             declare function @resolved_in_src() -> i32\n\
             function @exported() -> i32 {\n\
               block ^entry:\n\
                 %a = call i32 @host_only()\n\
                 %b = call i32 @resolved_in_src()\n\
                 %c = binary add i32 %a, %b\n\
                 return i32 %c\n\
             }\n\
             import @host_only \"env\" \"host_only\"\n\
             import @resolved_in_src \"env\" \"resolved_in_src\"\n\
             export @exported \"exported\"\n",
            "wasm_dst.lowir",
        );
        let src = parse_unit(
            "target wasi 1\n\
             declare function @host_only() -> i32\n\
             function @resolved_in_src() -> i32 {\n\
               block ^entry:\n\
                 %h = call i32 @host_only()\n\
                 return i32 %h\n\
             }\n\
             import @host_only \"env\" \"host_only\"\n",
            "wasm_src.lowir",
        );
        merge_program(&mut dst, src, 1).expect("merge");
        assert_valid(&dst);
        assert_eq!(dst.function_bindings.len(), 2);
        assert_eq!(
            dst.function_bindings.iter().filter(|b| b.imported).count(),
            1
        );
    }

    #[test]
    fn map_location_clears_src_debug_scopes_even_when_dst_debug_is_present() {
        let mut dst = parse_unit(
            "declare function @dep_fn() -> i32\n\
             function @root_fn() -> i32 !dbg(root.rs, 1, 1, 1) {\n\
               block ^entry:\n\
                 %r = call i32 @dep_fn() !dbg(root.rs, 2, 5, 1)\n\
                 return i32 %r !dbg(root.rs, 2, 5, 1)\n\
             }\n\
             debug_scope 1 @root_fn 0\n",
            "dst_dbg.lowir",
        );
        assert!(!dst.debug.is_null());

        let src = parse_unit(
            "function @dep_fn() -> i32 !dbg(dep.rs, 10, 1, 2) {\n\
               block ^entry:\n\
                 return i32 7 !dbg(dep.rs, 11, 5, 3)\n\
             }\n\
             debug_scope 1 @dep_fn 0\n\
             debug_scope 2 @dep_fn 1\n\
             debug_scope 3 @dep_fn 2\n",
            "src_dbg.lowir",
        );
        assert!(!src.debug.is_null());

        let sym_map = merge_program(&mut dst, src, 1).expect("merge with -g");
        assert_valid(&dst);

        // Root function retains its own valid dst.debug scope id.
        let root_name = dst.intern_name(b"root_fn").unwrap();
        let root_id = dst.find_symbol(root_name);
        let root_fn = &dst.functions[dst.symbols[root_id as usize].detail as usize];
        assert_eq!(root_fn.location.scope, 1);

        // Merged src function and its body locations must have scope == 0.
        let dep_dst_id = sym_map[0];
        let dep_fn = &dst.functions[dst.symbols[dep_dst_id as usize].detail as usize];
        assert_eq!(dep_fn.location.scope, 0);
        let dep_body = dep_fn.body.get().expect("dep_fn body");
        assert!(!dep_body.locations.is_empty());
        for loc in &dep_body.locations {
            assert_eq!(loc.scope, 0);
        }
    }

    #[test]
    fn convention_mismatch_and_prepopulated_jump_thunks_return_merge_error() {
        // Weak definition in dst replaced by strong definition in src with different convention.
        let mut dst_weak = parse_unit(
            "function @conv_clash(%x : i32) -> i32 [binding=weak] {\n\
               block ^entry:\n\
                 return i32 %x\n\
             }\n",
            "dst_weak.lowir",
        );
        let src_strong = parse_unit(
            "function @conv_clash(%x : i32) -> i32 [convention=win64] {\n\
               block ^entry:\n\
                 return i32 %x\n\
             }\n",
            "src_strong.lowir",
        );
        assert!(merge_program(&mut dst_weak, src_strong, 1).is_err());

        // Strong definition in dst with losing weak definition in src of different convention.
        let mut dst_strong = parse_unit(
            "function @conv_clash(%x : i32) -> i32 {\n\
               block ^entry:\n\
                 return i32 %x\n\
             }\n",
            "dst_strong.lowir",
        );
        let src_weak = parse_unit(
            "function @conv_clash(%x : i32) -> i32 [binding=weak, convention=win64] {\n\
               block ^entry:\n\
                 return i32 %x\n\
             }\n",
            "src_weak.lowir",
        );
        assert!(merge_program(&mut dst_strong, src_weak, 1).is_err());

        // Pre-populated jump_thunks on either dst or src must be rejected instead of dropped.
        let mut dst_thunk = parse_unit(
            "function @f() -> i32 {\n  block ^entry:\n    return i32 1\n}\n",
            "dst_thunk.lowir",
        );
        let src_plain = parse_unit(
            "function @g() -> i32 {\n  block ^entry:\n    return i32 2\n}\n",
            "src_plain.lowir",
        );
        dst_thunk
            .jump_thunks
            .push(crate::lowir_program_h::JumpThunk {
                symbol: 0,
                target: 0,
                this_index: 0,
                adjustment: 0,
                vcall_offset: 0,
            });
        assert!(merge_program(&mut dst_thunk, src_plain, 1).is_err());
    }

    #[test]
    fn program_merger_reuses_dst_state_across_multiple_units() {
        let mut root = parse_unit(
            "declare function @mid(%x : i32) -> i32\n\
             declare function @leaf() -> i64\n\
             function @main() -> i32 [role=entry] {\n\
               block ^entry:\n\
                 %a = call i32 @mid(10)\n\
                 %b = call i64 @leaf()\n\
                 %bt = convert trunc i32 i64 %b\n\
                 %s = binary add i32 %a, %bt\n\
                 return i32 %s\n\
             }\n",
            "root.lowir",
        );
        let u1 = parse_unit(
            "function @priv() -> i64 [binding=internal] {\n\
               block ^entry:\n\
                 return i64 5\n\
             }\n\
             function @mid(%x : i64) -> i64 [binding=weak] {\n\
               block ^entry:\n\
                 return i64 %x\n\
             }\n\
             declare function @leaf() -> i32\n",
            "u1.lowir",
        );
        let u2 = parse_unit(
            "function @priv() -> i32 [binding=internal] {\n\
               block ^entry:\n\
                 return i32 32\n\
             }\n\
             function @mid(%x : i64) -> i64 {\n\
               block ^entry:\n\
                 %p = call i32 @priv()\n\
                 %pz = convert zext i64 i32 %p\n\
                 %r = binary add i64 %x, %pz\n\
                 return i64 %r\n\
             }\n\
             function @leaf() -> i32 {\n\
               block ^entry:\n\
                 return i32 7\n\
             }\n",
            "u2.lowir",
        );

        {
            let mut merger = ProgramMerger::new(&mut root);
            merger.merge(u1, 1).expect("merge u1");
            merger.merge(u2, 2).expect("merge u2");
        }
        assert_valid(&root);
    }
}
