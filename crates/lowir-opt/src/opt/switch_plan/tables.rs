use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_instruction_h::{BlockId, Value};
use super::lowir_program_h::{FunctionBody, Parameter};
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, TypeKind, ValueKind, integer_bits};
use super::switch_plan_h::{CaseCluster, kNativeSwitchClusters, kNativeSwitchTargets};
use crate::compat::{BadAlloc, stable_sort, vector};

#[derive(Default)]
struct TargetHash;
impl FlatMapHash<u32> for TargetHash {
    fn hash(&self, target: &u32) -> u64 {
        *target as u64
    }
}

pub fn cluster_switch_cases(
    cases: &mut [(i64, u32)],
    clusters: &mut Vec<CaseCluster>,
    targets: &mut Vec<u32>,
    target_limit: u32,
) -> Result<(), BadAlloc> {
    stable_sort::stable_sort(cases, |a, b| a.0 < b.0);
    clusters.clear();
    targets.clear();
    let mut seen = FlatMap::<u32, u8, TargetHash>::new();
    for &(value, target) in cases.iter() {
        if !clusters.is_empty() && clusters.last().unwrap().hi == value {
            continue;
        }
        if !clusters.is_empty()
            && clusters.last().unwrap().target == target
            && clusters.last().unwrap().hi != i64::MAX
            && clusters.last().unwrap().hi + 1 == value
        {
            clusters.last_mut().unwrap().hi = value;
        } else {
            vector::push(
                clusters,
                CaseCluster {
                    lo: value,
                    hi: value,
                    target,
                },
            )?;
        }
        if targets.len() > target_limit as usize {
            continue;
        }
        if target_limit <= 8 {
            if !targets.contains(&target) {
                vector::push(targets, target)?;
            }
        } else if seen.find(&target).is_null() {
            seen.insert(&target, &1)?;
            vector::push(targets, target)?;
        }
    }
    Ok(())
}

pub fn dense_switch(
    cases: &[(i64, u32)],
    maximum_entries: u32,
    spread: u32,
    minimum_cases: u32,
) -> bool {
    if cases.is_empty() || cases.len() < minimum_cases as usize {
        return false;
    }
    let span = (cases.last().unwrap().0 as u64).wrapping_sub(cases.first().unwrap().0 as u64);
    span < maximum_entries as u64
        && span.wrapping_add(1) <= (spread as u64).wrapping_mul(cases.len() as u64)
}

pub fn native_table(cases: &[(i64, u32)], clusters: u32, targets: u32) -> bool {
    if cases.is_empty() {
        return false;
    }
    let span = (cases.last().unwrap().0 as u64).wrapping_sub(cases.first().unwrap().0 as u64);
    let many = targets > kNativeSwitchTargets
        || (clusters >= kNativeSwitchClusters && !(span < 64 && targets == 1));
    many && dense_switch(cases, 4096, 10, kNativeSwitchClusters)
}

/// Whether all that block `b` does is to say that nothing reaches it. A switch
/// with such a default has a case for every value that its selector takes.
pub fn bare_unreachable(body: &FunctionBody, b: BlockId) -> bool {
    let block = &body.blocks[b as usize];
    block.first == block.last
        && body
            .instructions
            .get(block.first as usize)
            .is_some_and(|only| only.op == Opcode::Unreachable)
}

/// The steps from a selector back to where its limit is stated.
const kLimitSteps: u32 = 4;
/// How many entries a table may gain so that it has one for every value.
const kAddedEntries: u64 = 8;

/// What the selector of a switch, an integer of kind `kind`, is less than: the
/// load that it comes from or the parameter that it is states a limit, or a
/// mask kept only its low bits.
pub fn selector_limit(
    body: &FunctionBody,
    parameters: &[Parameter],
    selector: Value,
    kind: TypeKind,
) -> Option<u64> {
    let mut v = selector;
    // A cut keeps the value if the limit fits what it leaves.
    let signed = matches!(
        kind,
        TypeKind::I8 | TypeKind::I16 | TypeKind::I32 | TypeKind::I64
    );
    let mut bits = integer_bits(kind) - u32::from(signed);
    if bits > 64 {
        return None;
    }
    let mut limit = None;
    for _ in 0..kLimitSteps {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        if v.index < body.parameter_count {
            limit = (parameters.get(v.index as usize)).map(|p| p.metadata.below);
            break;
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        match def.op {
            Opcode::Load => {
                limit = def.limit();
                break;
            }
            Opcode::Binary if BinaryOp(def.sub) == BinaryOp::And => {
                let mask = def.ops[1];
                if !mask.is(ValueKind::Integer) {
                    return None;
                }
                limit = body.literals[mask.index as usize].low.checked_add(1);
                break;
            }
            Opcode::Copy if def.r#type.is_integer() => {}
            Opcode::Convert
                if matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc)
                    && def.r#type.is_integer() =>
            {
                bits = bits.min(integer_bits(def.r#type.kind()));
            }
            _ => return None,
        }
        v = def.ops[0];
    }
    limit.filter(|&n| n != 0 && (bits >= 64 || n <= 1 << bits))
}

/// The entries of a table that has one for each value of a selector below
/// `limit`, if these are few more than the `span + 1` from the case `first` to
/// the last one. Nothing has to test the range before such a table is read.
pub fn whole_table(first: i64, span: u64, limit: Option<u64>) -> Option<u64> {
    let limit = limit?;
    let inside = first >= 0 && span < limit && first as u64 <= limit - 1 - span;
    (inside && limit <= 2 * (span + 1) + kAddedEntries).then_some(limit)
}

#[cfg(test)]
mod tests {
    use super::whole_table;

    #[test]
    fn a_whole_table_has_an_entry_for_each_value() {
        // Cases from 1 to 7 of what is less than 9.
        assert_eq!(whole_table(1, 6, Some(9)), Some(9));
        assert_eq!(whole_table(0, 6, Some(7)), Some(7));
        assert_eq!(whole_table(1, 6, None), None);
        // A case that never comes needs no entry, so there is no such table.
        assert_eq!(whole_table(1, 6, Some(7)), None);
        assert_eq!(whole_table(-1, 6, Some(9)), None);
        assert_eq!(whole_table(i64::MAX, 6, Some(9)), None);
        // Too many entries for values without a case.
        assert_eq!(whole_table(0, 6, Some(22)), Some(22));
        assert_eq!(whole_table(0, 6, Some(23)), None);
    }
}
