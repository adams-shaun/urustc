# Sub-range copies into a private tuple slot (with disjoint sibling field
# stores and identical-source copies across branches) forward directly from the
# original, and copies from a readonly parameter survive arbitrary calls.

global @source_buf : obj<672x8> = {
  i64 11
  i64 23
  zero 656
}

global @obj_buf : obj<552x8> = {
  i64 3
  i64 5
  i64 7
  i64 31
  zero 520
}

function @sink_pair(%p : ptr, %tag : i8) -> i64 [no_inline=yes] {
  block ^entry:
    %v0 = load i64 %p
    %p1 = index inbounds u8 %p, 8
    %v1 = load i64 %p1
    %t64 = convert zext i64 i8 %tag
    %s = binary add i64 %v0, %v1
    %r = binary add i64 %s, %t64
    return i64 %r
}

function @clone_side(%out : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load i64 %src
    store i64 %a, %out
    %p1 = index inbounds u8 %src, 8
    %b = load i64 %p1
    %o1 = index inbounds u8 %out, 8
    store i64 %b, %o1
    %p2 = index inbounds u8 %src, 16
    %c = load i64 %p2
    %o2 = index inbounds u8 %out, 16
    store i64 %c, %o2
    return void
}

function @branch_tuple_copy(%cond : i1, %t1 : i8, %t2 : i8, %src : ptr [alias=readonly, object_bytes=672]) -> i64 [no_inline=yes] {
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

function @overlapping_subrange_keeps_copy(%src : ptr [alias=readonly, object_bytes=672]) -> i64 [no_inline=yes] {
  slot $tuple : obj<680x8>
  slot $dst : obj<672x8>

  block ^entry:
    %tp = addr $tuple
    copyobj 672x8 %src, %tp
    %mid = index inbounds u8 %tp, 8
    store i64 41, %mid
    copyobj 672x8 %tp, $dst
    %dp = addr $dst
    %res = call i64 @sink_pair(%dp, 0)
    return i64 %res
}

function @readonly_survives_call(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=552], %src : ptr [alias=readonly, object_bytes=552]) -> void [no_inline=yes] {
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

function @mutable_source_keeps_snapshot(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=552], %src : ptr) -> void [no_inline=yes] {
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

function @main() -> i32 [role=entry] {
  slot $out1 : obj<552x8>
  slot $out2 : obj<552x8>

  block ^entry:
    %sp = addr @source_buf
    %a = call i64 @branch_tuple_copy(1, 5, 9, %sp)
    %b = call i64 @overlapping_subrange_keeps_copy(%sp)
    %op = addr @obj_buf
    %o1 = addr $out1
    call void @readonly_survives_call(%o1, %op)
    %o2 = addr $out2
    call void @mutable_source_keeps_snapshot(%o2, %op)
    %p1 = index inbounds u8 %o1, 24
    %v1 = load i64 %p1
    %p2 = index inbounds u8 %o2, 24
    %v2 = load i64 %p2
    %s1 = binary add i64 %a, %b
    %s2 = binary add i64 %s1, %v1
    %s3 = binary add i64 %s2, %v2
    %low = convert trunc i32 i64 %s3
    %status = binary and i32 %low, 127
    return i32 %status
}
