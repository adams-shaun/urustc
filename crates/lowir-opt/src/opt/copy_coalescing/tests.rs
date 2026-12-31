use super::{body_of, optimize, optimize_at_level};

#[test]
fn exclusive_result_named_across_unkept_calls_and_post_copy_cleanup() {
    let source = r#"
declare function @extern_drop(%p : ptr) -> void
declare function @may_panic(%x : i64) -> void
declare function @extern_capture(%p : ptr) -> void
declare function @resume_ex(%e : ptr) -> void [return=noreturn]

function @init_big(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    zeroinit 560x8 %out
    store i64 %v, %out
    return void
}

function @bump_big(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = binary add i64 %a, 1
    store i64 %b, %p
    return void
}

function @chain_and_deferred_drop(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %cond : i1) -> void [binding=strong, object=chain_and_deferred_drop, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $s1 : obj<560x8>
  slot $s2 : obj<560x8>
  slot $other : obj<8x8>
  slot $ex : ptr
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    %ao = addr $other
    store i64 %v, %ao
    eh_cleanup ^land1
    call void @may_panic(%v)
    eh_end
    call void @bump_big(%a0)
    %a1 = addr $s1
    copyobj 560x8 %a0, %a1
    call void @bump_big(%a1)
    %a2 = addr $s2
    copyobj 560x8 %a1, %a2
    branch %cond, ^left, ^right
  block ^left:
    copyobj 560x8 %a2, %out
    call void @extern_drop(%ao)
    return void
  block ^right:
    copyobj 560x8 %a2, %out
    call void @extern_drop(%ao)
    return void
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    call void @extern_drop(%ao)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @captured_before_drop(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=strong, object=captured_before_drop, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    call void @extern_capture(%a0)
    %ao = addr $other
    store i64 %v, %ao
    copyobj 560x8 %a0, %out
    call void @extern_drop(%ao)
    return void
}

function @partial_return_skips_copy(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %cond : i1) -> void [binding=strong, object=partial_return_skips_copy, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    %ao = addr $other
    store i64 %v, %ao
    branch %cond, ^do_copy, ^skip_copy
  block ^do_copy:
    copyobj 560x8 %a0, %out
    call void @extern_drop(%ao)
    return void
  block ^skip_copy:
    call void @extern_drop(%ao)
    return void
}

function @handler_reads_slot_after_copy(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=strong, object=handler_reads_slot_after_copy, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $ex : ptr
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    copyobj 560x8 %a0, %out
    eh_cleanup ^land1
    call void @may_panic(%v)
    eh_end
    return void
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    call void @bump_big(%a0)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}
"#;
    let output = optimize(source);
    let ok = body_of(&output, "chain_and_deferred_drop");
    assert_eq!(ok.matches("obj<560x8>").count(), 0, "{ok}");
    assert_eq!(ok.matches("copyobj").count(), 0, "{ok}");
    assert!(ok.contains("call void @init_big(%out, %v)"), "{ok}");
    assert_eq!(ok.matches("call void @bump_big(%out)").count(), 2, "{ok}");
    for name in [
        "captured_before_drop",
        "partial_return_skips_copy",
        "handler_reads_slot_after_copy",
    ] {
        let body = body_of(&output, name);
        assert_eq!(body.matches("obj<560x8>").count(), 1, "{name}:\n{body}");
        assert_eq!(body.matches("copyobj 560x8").count(), 1, "{name}:\n{body}");
    }
}

#[test]
fn a_builtin_return_can_still_alias_the_local_after_the_result_copy() {
    let output = optimize(
        r#"
declare function @memchr(%p : ptr, %ch : i32, %len : i64) -> ptr [unwind=no, linkage=c, binding=strong, object=memchr]

function @make(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %n : i64) -> void [binding=strong, object=make, no_inline=yes] {
  slot $s : obj<560x8>
  block ^entry:
    %p = addr $s
    zeroinit 560x8 %p
    %q = call ptr @memchr(%p, 0, %n)
    copyobj 560x8 %p, %out
    store volatile i8 42, %q
    return void
}
"#,
    );
    assert!(output.contains("copyobj 560x8 %p, %out"), "{output}");
}

#[test]
fn forward_a_snapshot_across_a_checked_edge_with_overlap() {
    let source = r#"
declare function @memmove(%dst : ptr, %src : ptr, %n : i64) -> ptr [unwind=no, linkage=c]

function @checked_move(%dst : ptr, %src : ptr, %limit : ptr, %i : i64) -> i64 {
  slot $tmp : obj<1008x16>
  block ^start:
    copyobj 1008x16 %src, $tmp
    %len = load i64 %limit
    %ok = cmp ult i64 %i, %len
    branch %ok, ^store, ^skip
  block ^store:
    %offset = binary mul i64 %i, 1008
    %to = index u8 %dst, %offset
    copyobj 1008x16 $tmp, %to
    return i64 1
  block ^skip:
    return i64 0
}

"#;
    for level in 1..=3 {
        let out = optimize_at_level(source, false, level);
        let good = body_of(&out, "checked_move");
        assert!(good.contains("call ptr @memmove("), "{good}");
        assert!(!good.contains("copyobj"), "{good}");
        for control in [
            source.replace("    %len =", "    store i64 73, %src\n    %len ="),
            source.replace(
                "    %len =",
                "    %other = load i64 %src\n    store i64 %other, %limit\n    %len =",
            ),
            source.replace(
                "    %len =",
                "    %saved = load i64 $tmp\n    store i64 %saved, %limit\n    %len =",
            ),
            source.replace("-> i64 {", "-> i64 [no_builtin=yes] {"),
            source.replace("linkage=c", "linkage=c, no_builtin=yes"),
            source.replace("linkage=c", "linkage=c, binding=weak"),
            source.replace("linkage=c", "linkage=c, visibility=hidden"),
            source.replace("linkage=c", "linkage=c, effects=readonly"),
            source.replace("linkage=c", "linkage=c, noalias_result=yes"),
            source.replace("copyobj 1008x16 $tmp", "copyobj 512x16 $tmp"),
            source.replace("unwind=no, linkage=c", "linkage=c"),
        ] {
            let out = optimize_at_level(&control, false, level);
            let body = body_of(&out, "checked_move");
            assert!(!body.contains("call ptr @memmove("), "{body}");
        }
    }
}

#[test]
fn sparse_private_slot_copy_forwards_stores_and_strips_dead_slot() {
    let source = r#"
declare function @use_cx(%p : ptr) -> i64
declare function @drop_big(%p : ptr) -> void
declare function @resume_ex(%e : ptr) -> void [return=noreturn]

function @noop_init(%p : ptr) -> void [binding=internal] {
  block ^entry:
    store i64 0, %p
    return void
}

function @sparse_option_none(%x : i64) -> i64 [binding=strong, object=sparse_option_none, no_inline=yes] {
  slot $cx : obj<5320x8>
  slot $none : obj<5288x8>
  slot $vec : obj<8x8>
  slot $ex : ptr
  block ^entry:
    store i64 -9223372036854775808, $none
    eh_cleanup ^land
    %vp = addr $vec
    call void @noop_init(%vp)
    eh_end
    %cxp = addr $cx
    %xp = index inbounds u8 %cxp, 5312
    store i64 %x, %xp
    %ep = index inbounds u8 %cxp, 24
    copyobj 5288x8 $none, %ep
    %r = call i64 @use_cx(%cxp)
    return i64 %r
  block ^land:
    %e = exception ptr
    eh_end
    store ptr %e, $ex
    %np = addr $none
    call void @drop_big(%np)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @sparse_nonzero_offset(%dst : ptr) -> void [binding=strong, object=sparse_nonzero_offset, no_inline=yes] {
  slot $none : obj<5264x8>
  block ^entry:
    %np = addr $none
    %tag = index inbounds u8 %np, 5184
    store i32 2, %tag
    copyobj 5264x8 $none, %dst
    return void
}

function @cross_block_write_keeps_copy(%dst : ptr, %cond : i1) -> void [binding=strong, object=cross_block_write_keeps_copy, no_inline=yes] {
  slot $s : obj<5264x8>
  block ^entry:
    %p = addr $s
    %f = index inbounds u8 %p, 8
    store i64 7, %f
    branch %cond, ^copy, ^done
  block ^copy:
    store i64 1, $s
    copyobj 5264x8 $s, %dst
    jump ^done
  block ^done:
    return void
}

function @misaligned_copy_keeps_copy(%dst : ptr) -> void [binding=strong, object=misaligned_copy_keeps_copy, no_inline=yes] {
  slot $s : obj<5264x8>
  block ^entry:
    store i64 9, $s
    copyobj 5264x1 $s, %dst
    return void
}
"#;
    let output = optimize(source);
    let none = body_of(&output, "sparse_option_none");
    assert_eq!(none.matches("copyobj").count(), 0, "{none}");
    assert_eq!(none.matches("obj<5288x8>").count(), 0, "{none}");
    assert!(none.contains("store i64 -9223372036854775808"), "{none}");

    let nonzero = body_of(&output, "sparse_nonzero_offset");
    assert_eq!(nonzero.matches("copyobj").count(), 0, "{nonzero}");
    assert_eq!(nonzero.matches("obj<5264x8>").count(), 0, "{nonzero}");
    assert!(nonzero.contains("store i32 2,"), "{nonzero}");

    for name in ["cross_block_write_keeps_copy", "misaligned_copy_keeps_copy"] {
        let body = body_of(&output, name);
        assert_eq!(body.matches("copyobj 5264").count(), 1, "{name}:\n{body}");
    }
}

#[test]
fn subrange_read_originals_and_readonly_param_forwarding() {
    let source = r#"
declare function @sink_pair(%p : ptr, %tag : i8) -> i64
declare function @clone_side(%out : ptr, %src : ptr) -> void

function @branch_tuple_copy(%cond : i1, %t1 : i8, %t2 : i8, %src : ptr [alias=readonly, object_bytes=672]) -> i64 [binding=strong, object=branch_tuple_copy, no_inline=yes] {
  slot $snap : obj<672x8>
  slot $tuple : obj<680x8>
  slot $dst : obj<672x8>
  block ^entry:
    copyobj 672x8 %src, $snap
    branch %cond, ^left, ^right
  block ^left:
    %tp0 = addr $tuple
    copyobj 672x8 $snap, %tp0
    %f0 = index inbounds u8 %tp0, 672
    store i8 %t1, %f0
    jump ^join
  block ^right:
    %tp1 = addr $tuple
    copyobj 672x8 $snap, %tp1
    %f1 = index inbounds u8 %tp1, 672
    store i8 %t2, %f1
    jump ^join
  block ^join:
    %tp2 = addr $tuple
    copyobj 672x8 %tp2, $dst
    %f2 = index inbounds u8 %tp2, 672
    %tag = load i8 %f2
    %dp = addr $dst
    %res = call i64 @sink_pair(%dp, %tag)
    return i64 %res
}

function @overlapping_subrange_keeps_copy(%cond : i1, %src : ptr [alias=readonly, object_bytes=672]) -> i64 [binding=strong, object=overlapping_subrange_keeps_copy, no_inline=yes] {
  slot $tuple : obj<680x8>
  slot $dst : obj<672x8>
  block ^entry:
    %tp = addr $tuple
    copyobj 672x8 %src, %tp
    %mid = index inbounds u8 %tp, 16
    store i64 99, %mid
    copyobj 672x8 %tp, $dst
    %dp = addr $dst
    %res = call i64 @sink_pair(%dp, 0)
    return i64 %res
}

function @readonly_survives_call(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=552], %src : ptr [alias=readonly, object_bytes=552]) -> void [binding=strong, object=readonly_survives_call, no_inline=yes] {
  slot $base : obj<528x8>
  slot $extra : obj<24x8>
  block ^entry:
    %sb = index inbounds u8 %src, 24
    %bp = addr $base
    copyobj 528x8 %sb, %bp
    %ep = addr $extra
    call void @clone_side(%ep, %src)
    %ob = index inbounds u8 %out, 24
    copyobj 528x8 $base, %ob
    copyobj 24x8 $extra, %out
    return void
}

function @mutable_source_keeps_snapshot(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=552], %src : ptr) -> void [binding=strong, object=mutable_source_keeps_snapshot, no_inline=yes] {
  slot $base : obj<528x8>
  slot $extra : obj<24x8>
  block ^entry:
    %sb = index inbounds u8 %src, 24
    %bp = addr $base
    copyobj 528x8 %sb, %bp
    %ep = addr $extra
    call void @clone_side(%ep, %src)
    %ob = index inbounds u8 %out, 24
    copyobj 528x8 $base, %ob
    copyobj 24x8 $extra, %out
    return void
}
"#;
    let output = optimize(source);
    let tuple = body_of(&output, "branch_tuple_copy");
    assert_eq!(tuple.matches("copyobj 672").count(), 1, "{tuple}");

    let overlap = body_of(&output, "overlapping_subrange_keeps_copy");
    assert_eq!(overlap.matches("copyobj 672").count(), 2, "{overlap}");

    let ro = body_of(&output, "readonly_survives_call");
    assert_eq!(ro.matches("copyobj 528").count(), 1, "{ro}");
    assert_eq!(ro.matches("obj<528x8>").count(), 0, "{ro}");

    let mut_src = body_of(&output, "mutable_source_keeps_snapshot");
    assert_eq!(mut_src.matches("copyobj 528").count(), 2, "{mut_src}");
}

#[test]
fn large_tuple_slot_splits_so_move_sharing_coalesces_distinct_arm_copies() {
    let source = r#"
function @fill_chars(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=1088], %v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    zeroinit 1088x8 %out
    store i64 %v, %out
    return void
}

function @consume_chars(%p : ptr, %tag : i8) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %t = convert zext i64 i8 %tag
    %s = binary add i64 %a, %t
    return i64 %s
}

function @two_source_tuple_merge(%cond : i1, %v : i64, %t1 : i8, %t2 : i8, %src : ptr) -> i64 [binding=strong, object=two_source_tuple_merge, no_inline=yes] {
  slot $alt : obj<1088x8>
  slot $tuple : obj<1096x8>
  slot $chars : obj<1088x8>
  block ^entry:
    branch %cond, ^left, ^right
  block ^left:
    %tp0 = addr $tuple
    copyobj 1088x8 %src, %tp0
    %f0 = index inbounds u8 %tp0, 1088
    store i8 %t1, %f0
    jump ^join
  block ^right:
    %ap = addr $alt
    call void @fill_chars(%ap, %v)
    %tp1 = addr $tuple
    copyobj 1088x8 %ap, %tp1
    %f1 = index inbounds u8 %tp1, 1088
    store i8 %t2, %f1
    jump ^join
  block ^join:
    %tp2 = addr $tuple
    copyobj 1088x8 %tp2, $chars
    %f2 = index inbounds u8 %tp2, 1088
    %tag = load i8 %f2
    %cp = addr $chars
    %res = call i64 @consume_chars(%cp, %tag)
    return i64 %res
}
"#;
    let output = optimize(source);
    let body = body_of(&output, "two_source_tuple_merge");
    assert_eq!(body.matches("obj<1096x8>").count(), 0, "{body}");
    assert_eq!(body.matches("copyobj 1088").count(), 1, "{body}");
}

#[test]
fn post_inline_read_originals_and_wide_checked_moves() {
    let source = r#"
declare function @memmove(%dst : ptr, %src : ptr, %n : i64) -> ptr [unwind=no, linkage=c]
declare function @init_state(%p : ptr) -> void

function @inspect_only(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index inbounds u8 %p, 1024
    %b = load i64 %q
    %sum = binary add i64 %a, %b
    return i64 %sum
}

function @mutate_field(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    store i64 99, %p
    return i64 %a
}

function @snapshot_across_inferred_readonly_call(%dst : ptr [alias=noalias, object_bytes=2048], %cond : i1) -> i64 [binding=strong, object=snapshot_across_inferred_readonly_call, no_inline=yes] {
  slot $state : obj<2048x8>
  slot $snap : obj<2048x8>
  block ^entry:
    %sp = addr $state
    call void @init_state(%sp)
    copyobj 2048x8 $state, $snap
    %tag = call i64 @inspect_only(%sp)
    branch %cond, ^commit, ^skip
  block ^commit:
    copyobj 2048x8 $snap, %dst
    return i64 %tag
  block ^skip:
    return i64 0
}

function @snapshot_across_mutating_call(%dst : ptr [alias=noalias, object_bytes=2048], %cond : i1) -> i64 [binding=strong, object=snapshot_across_mutating_call, no_inline=yes] {
  slot $state : obj<2048x8>
  slot $snap : obj<2048x8>
  block ^entry:
    %sp = addr $state
    call void @init_state(%sp)
    copyobj 2048x8 $state, $snap
    %tag = call i64 @mutate_field(%sp)
    branch %cond, ^commit, ^skip
  block ^commit:
    copyobj 2048x8 $snap, %dst
    return i64 %tag
  block ^skip:
    return i64 0
}

function @wide_checked_move_over_switch_and_select(%dst : ptr, %src : ptr, %limit : ptr, %mode : u32, %i : i64) -> i64 [no_inline=yes] {
  slot $tmp : obj<4096x16>
  block ^start:
    copyobj 4096x16 %src, $tmp
    switch %mode, ^skip, 1:^guard, 2:^other
  block ^guard:
    %len = load i64 %limit
    %neg = unary neg i64 %i
    %pos = cmp ge i64 %i, 0
    %idx = select i64 %pos, %i, %neg
    %ok = cmp ult i64 %idx, %len
    branch %ok, ^store, ^skip
  block ^store:
    %offset = binary mul i64 %idx, 4096
    %to = index u8 %dst, %offset
    copyobj 4096x16 $tmp, %to
    return i64 1
  block ^other:
    return i64 2
  block ^skip:
    return i64 0
}
"#;
    let output = optimize(source);

    let inferred = body_of(&output, "snapshot_across_inferred_readonly_call");
    assert_eq!(
        inferred.matches("obj<2048x8>").count(),
        1,
        "expected post-inlining READ_ORIGINALS to eliminate $snap after @inspect_only is inferred readonly+unkept:\n{inferred}"
    );
    assert_eq!(
        inferred.matches("copyobj 2048").count(),
        1,
        "expected only the conditional copyobj from $state to %out to remain:\n{inferred}"
    );

    let mutated = body_of(&output, "snapshot_across_mutating_call");
    assert_eq!(
        mutated.matches("obj<2048x8>").count(),
        2,
        "mutating call must retain private $snap:\n{mutated}"
    );
    assert_eq!(
        mutated.matches("copyobj 2048").count(),
        2,
        "mutating call must retain both copyobjs:\n{mutated}"
    );

    let wide = body_of(&output, "wide_checked_move_over_switch_and_select");
    assert!(
        wide.contains("call ptr @memmove(") && !wide.contains("copyobj"),
        "expected 4096-byte checked snapshot across switch+select+branch to join into @memmove:\n{wide}"
    );
    assert_eq!(
        wide.matches("obj<4096x16>").count(),
        0,
        "expected dead 4096-byte snapshot slot to be removed:\n{wide}"
    );

    let dirty_control = source.replace(
        "    %len = load i64 %limit",
        "    store i64 7, %limit\n    %len = load i64 %limit",
    );
    let dirty_out = optimize(&dirty_control);
    let dirty_wide = body_of(&dirty_out, "wide_checked_move_over_switch_and_select");
    assert!(
        !dirty_wide.contains("call ptr @memmove(") && dirty_wide.contains("copyobj 4096x16"),
        "store on intermediate guard block must block JOIN_CHECKED_MOVES:\n{dirty_wide}"
    );
}
