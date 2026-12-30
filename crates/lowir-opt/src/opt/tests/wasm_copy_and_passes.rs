use super::{optimize_at_level, parse_program};
use crate::compat::byte_string::ByteString;
use crate::copy_coalescing_cpp::COALESCE_COPIES;
use crate::lowir_text_writer_cpp::write_program;
use crate::optimizer_h::OptimizerStats;
use crate::passes_h::with_function_context;

#[test]
fn wasm_forwards_multi_use_staging_slot_and_removes_write_only_slot() {
    // Models a Rust `?` (`Try::branch`) staging slot `$stage` that is written
    // and read on both the Ok and Err arms (so `slot_uses > 2`), with the Err
    // arm copying a sub-range at non-zero offset +4. Both arms must forward
    // directly from `$src` and drop the dead staging slot writes.
    let source = r#"
target wasm32 1

declare function @produce(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=24], %flag : u32) -> void

function @forward_query(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %flag : u32) -> void [no_inline=yes] {
  slot $src : obj<24x4>
  slot $stage : obj<24x4>
  slot $err_tmp : obj<16x4>
  block ^entry:
    %src_addr = addr $src
    call void @produce(%src_addr, %flag)
    %tag = load u32 $src
    %ok = cmp ne u32 %tag, 0
    branch %ok, ^ok, ^err
  block ^err:
    store u32 0, $stage
    %src_err = index inbounds u8 %src_addr, 4
    %stage_addr = addr $stage
    %stage_err = index inbounds u8 %stage_addr, 4
    copyobj 16x4 %src_err, %stage_err
    copyobj 16x4 %stage_err, $err_tmp
    store u32 2, %out
    %out_err = index inbounds u8 %out, 4
    copyobj 16x4 $err_tmp, %out_err
    return void
  block ^ok:
    copyobj 24x4 $src, $stage
    %out_ok = index inbounds u8 %out, 16
    copyobj 24x4 $stage, %out_ok
    store u32 0, %out
    return void
}
"#;
    let output = optimize_at_level(source, false, 3);
    assert!(
        !output.contains("$stage") && !output.contains("$err_tmp"),
        "expected staging and err_tmp slots to vanish:\n{output}"
    );
    assert!(
        output.matches("copyobj").count() <= 2,
        "expected at most 2 copyobj (one per arm):\n{output}"
    );
}

#[test]
fn wasm_does_not_forward_modified_staging_slot() {
    // Soundness guard: if a store modifies the staging slot between copy 1 and
    // copy 2, copy 2 must NOT bypass the staging slot.
    let source = r#"
target wasm32 1

function @produce(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32) -> void [no_inline=yes] {
  block ^entry:
    store u32 %x, %out
    return void
}

function @modified_stage(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32, %patch : u32) -> void [no_inline=yes] {
  slot $src : obj<80x4>
  slot $stage : obj<80x4>
  block ^entry:
    %src_addr = addr $src
    call void @produce(%src_addr, %x)
    %tag = load u32 $src
    %ok = cmp ne u32 %tag, 2
    branch %ok, ^ok, ^err
  block ^err:
    store u32 2, $stage
    copyobj 80x4 $stage, %out
    return void
  block ^ok:
    copyobj 80x4 $src, $stage
    %stage_addr = addr $stage
    %field = index inbounds u8 %stage_addr, 60
    store u32 %patch, %field
    copyobj 80x4 $stage, %out
    return void
}
"#;
    let output = optimize_at_level(source, false, 3);
    assert!(
        output.contains("store u32 %patch"),
        "store of %patch must be preserved:\n{output}"
    );
}

#[test]
fn wasm_name_returned_slot_eliminates_result_copy_with_deferred_field_store() {
    // Models `RulesEnvironment::for_flow`: calls a sub-producer into a local
    // 80-byte Result slot, returns Err directly after reading the payload, or
    // copies the full 80-byte Ok payload to `%out` and patches one field.
    // `name_returned_slot_o3` must pass `%out` directly to `@produce` and drop
    // both the 80-byte slot and the 80-byte copyobj.
    let source = r#"
target wasm32 1

function @produce(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32) -> void [no_inline=yes] {
  block ^entry:
    store u32 %x, %out
    return void
}

function @env_for_flow(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32, %cost : u32) -> void [no_inline=yes] {
  slot $res : obj<80x4>
  slot $stage : obj<80x4>
  slot $err_tmp : obj<16x4>
  block ^entry:
    %res_addr = addr $res
    call void @produce(%res_addr, %x)
    %tag = load u32 $res
    %ok = cmp ne u32 %tag, 2
    branch %ok, ^ok, ^err
  block ^err:
    store u32 2, $stage
    %res_err = index inbounds u8 %res_addr, 4
    %stage_addr = addr $stage
    %stage_err = index inbounds u8 %stage_addr, 4
    copyobj 16x4 %res_err, %stage_err
    copyobj 16x4 %stage_err, $err_tmp
    store u32 2, %out
    %out_err = index inbounds u8 %out, 4
    copyobj 16x4 $err_tmp, %out_err
    return void
  block ^ok:
    copyobj 80x4 $res, $stage
    copyobj 80x4 $stage, %out
    %out_cost = index inbounds u8 %out, 60
    store u32 %cost, %out_cost
    return void
}
"#;
    let output = optimize_at_level(source, false, 3);
    assert!(
        !output.contains("slot $"),
        "expected zero stack slots after staging coalescing + Result NRVO:\n{output}"
    );
    assert!(
        !output.contains("copyobj"),
        "expected zero copyobj instructions:\n{output}"
    );
    assert!(
        output.contains("call void @produce(%out"),
        "expected @produce to write directly into %out:\n{output}"
    );
}

#[test]
fn wasm_o3_forwards_entry_copy_and_sinks_branch_loads() {
    let source = r#"
target wasm32 1

function @entry_copy_and_sink(%p : ptr [alias=readonly, object_bytes=32], %cond : u32) -> u32 [no_inline=yes] {
  slot $copy : obj<32x4>
  block ^entry:
    copyobj 32x4 %p, $copy
    %a_ptr = addr $copy
    %a = load u32 %a_ptr
    %b_ptr = index inbounds u8 %a_ptr, 16
    %b = load u32 %b_ptr
    %c = cmp ne u32 %cond, 0
    branch %c, ^then, ^else
  block ^then:
    %sum = binary add u32 %a, %b
    return u32 %sum
  block ^else:
    return u32 %a
}
"#;
    let output = optimize_at_level(source, false, 3);
    assert!(
        !output.contains("copyobj"),
        "expected FORWARD_ENTRY_COPY to remove entry copyobj on wasm32:\n{output}"
    );
    assert!(
        !output.contains("slot $"),
        "expected local snapshot slot to disappear on wasm32:\n{output}"
    );
}

/// The last read of `$stage` is behind more steps than the search for an
/// address takes, so the writes to the slot have to stay.
#[test]
fn a_slot_read_behind_many_steps_is_not_write_only() {
    let steps: String = (1..=9)
        .map(|k| format!("    %p{k} = index inbounds u8 %p{}, 4\n", k - 1))
        .collect();
    let mut program = parse_program(&format!(
        "
function @far(%from : ptr) -> i32 {{
  slot $stage : obj<64x4>
  slot $other : obj<64x4>
  block ^entry:
    copyobj 64x4 %from, $stage
    copyobj 64x4 $stage, $other
    %p0 = addr $stage
{steps}    %far = load i32 %p9
    %near = load i32 $other
    %r = binary add i32 %far, %near
    return i32 %r
}}"
    ));
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |c| {
        (COALESCE_COPIES.run)(c).unwrap();
    });
    let mut text = ByteString::new();
    write_program(&program, &mut text).unwrap();
    let text = String::from_utf8_lossy(text.as_bytes());
    assert!(text.contains("copyobj 64x4 %from, $other"), "{text}");
    assert!(text.contains("copyobj 64x4 %from, $stage"), "{text}");
}
