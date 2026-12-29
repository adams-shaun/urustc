use super::{body_of, optimize_at_level};

#[test]
fn search_loop_exit_i128_keeps_valid_phis_at_o1_and_unrolls_at_o3() {
    let source = r#"
function @find_index(%arr : ptr, %needle : u8) -> i64 [no_inline=yes] {
  slot $res : i128

  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^cont: %next]
    %done = cmp eq i64 %i, 4
    branch %done, ^not_found, ^body

  block ^body:
    %p = index inbounds u8 %arr, %i
    %v = load u8 %p
    %hit = cmp eq u8 %v, %needle
    branch %hit, ^matched, ^missed

  block ^matched:
    %hi = convert zext i128 i64 %i
    %shifted = binary shl i128 %hi, 64
    %packed = binary or i128 %shifted, 1
    store i128 %packed, $res
    jump ^check

  block ^missed:
    store i128 2, $res
    jump ^check

  block ^check:
    %cur = load i128 $res
    %tag = convert trunc i64 i128 %cur
    %keep = cmp eq i64 %tag, 2
    branch %keep, ^cont, ^exit

  block ^cont:
    %next = binary add i64 %i, 1
    jump ^loop

  block ^exit:
    %out_hi = binary ushr i128 %cur, 64
    %idx = convert trunc i64 i128 %out_hi
    %none = cmp eq i64 %tag, 0
    branch %none, ^not_found, ^found

  block ^not_found:
    return i64 999

  block ^found:
    return i64 %idx
}
"#;
    // At -O1 (before wide_integers runs at -O2+), search-loop unrolling must
    // not emit an invalid `phi i128` for the live-out load.
    let o1 = optimize_at_level(source, false, 1);
    let o1_body = body_of(&o1, "find_index");
    assert!(
        !o1_body.contains("phi i128"),
        "unexpected phi i128 at -O1:\n{o1_body}"
    );

    // At -O3, expand_wide_integers splits $res into i64 halves first, so the
    // 4-iteration search loop still unrolls cleanly without any phi i128.
    let o3 = optimize_at_level(source, false, 3);
    let o3_body = body_of(&o3, "find_index");
    assert!(
        !o3_body.contains("phi i128"),
        "unexpected phi i128 at -O3:\n{o3_body}"
    );
}

#[test]
fn tail_recursion_and_devirtualization_skip_i128_phis_at_o1() {
    let tail_src = r#"
function @sum_wide(%n : i64, %acc : i128) -> i128 [no_inline=yes] {
  block ^entry:
    %done = cmp eq i64 %n, 0
    branch %done, ^base, ^step

  block ^base:
    return i128 %acc

  block ^step:
    %next_n = binary sub i64 %n, 1
    %next_acc = binary add i128 %acc, 1
    %res = call i128 @sum_wide(%next_n, %next_acc)
    return i128 %res
}

function @accum_wide(%n : i64) -> i128 [no_inline=yes] {
  block ^entry:
    %done = cmp eq i64 %n, 0
    branch %done, ^base, ^step

  block ^base:
    return i128 0

  block ^step:
    %next_n = binary sub i64 %n, 1
    %sub = call i128 @accum_wide(%next_n)
    %inc = convert zext i128 i64 %n
    %sum = binary add i128 %sub, %inc
    return i128 %sum
}
"#;
    for level in [1, 2] {
        let out = optimize_at_level(tail_src, false, level);
        assert!(
            !body_of(&out, "sum_wide").contains("phi i128"),
            "unexpected phi i128 from tail_recursion param at -O{level}:\n{out}"
        );
        assert!(
            !body_of(&out, "accum_wide").contains("phi i128"),
            "unexpected phi i128 from tail_recursion accumulator at -O{level}:\n{out}"
        );
    }

    let vcall_src = r#"
global @vtable : obj<8x8> [storage=readonly] = {
  ptr addr @impl_wide
}

function @impl_wide(%self : ptr, %x : i64) -> i128 {
  block ^entry:
    %w = convert zext i128 i64 %x
    %hi = binary shl i128 %w, 64
    %out = binary or i128 %hi, 1
    return i128 %out
}

declare function @clobber(%p : ptr) -> void

function @dispatch_wide(%x : i64) -> i64 [no_inline=yes] {
  slot $obj : obj<8x8>

  block ^entry:
    %p = addr $obj
    %vt = addr @vtable
    store ptr %vt, %p
    call void @clobber(%p)
    %loaded_vt = load ptr %p
    %fp = load ptr %loaded_vt
    %res = call i128 %fp(%p, %x) as (%arg0 : ptr, %arg1 : i64) -> i128
    %hi = binary ushr i128 %res, 64
    %out = convert trunc i64 i128 %hi
    return i64 %out
}
"#;
    let o1_vcall = optimize_at_level(vcall_src, false, 1);
    assert!(
        !body_of(&o1_vcall, "dispatch_wide").contains("phi i128"),
        "unexpected phi i128 from virtual_calls:\n{o1_vcall}"
    );
}
