# A non-escaped object slot larger than 512 bytes whose accesses partition into
# disjoint sub-ranges alongside a CopyObject sub-range (such as a (Large, u8)
# tuple) splits into separate slots, exposing the scalar field to promotion and
# the exact-size sub-object slot to move-sharing coalescing.

global @initial_buf : obj<672x8> = {
  i64 13
  zero 664
}

function @fill_chars(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=672], %v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    zeroinit 672x8 %out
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

function @two_source_tuple_merge(%cond : i1, %v : i64, %t1 : i8, %t2 : i8, %src : ptr) -> i64 [no_inline=yes] {
  slot $alt : obj<672x8>
  slot $tuple : obj<680x8>
  slot $chars : obj<672x8>

  block ^entry:
    branch %cond, ^left, ^right

  block ^left:
    %tp0 = addr $tuple
    copyobj 672x8 %src, %tp0
    %f0 = index inbounds u8 %tp0, 672
    store i8 %t1, %f0
    jump ^join

  block ^right:
    %ap = addr $alt
    call void @fill_chars(%ap, %v)
    %tp1 = addr $tuple
    copyobj 672x8 %ap, %tp1
    %f1 = index inbounds u8 %tp1, 672
    store i8 %t2, %f1
    jump ^join

  block ^join:
    %tp2 = addr $tuple
    copyobj 672x8 %tp2, $chars
    %f2 = index inbounds u8 %tp2, 672
    %tag = load i8 %f2
    %cp = addr $chars
    %res = call i64 @consume_chars(%cp, %tag)
    return i64 %res
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %sp = addr @initial_buf
    %a = call i64 @two_source_tuple_merge(1, 29, 3, 7, %sp)
    %b = call i64 @two_source_tuple_merge(0, 29, 3, 7, %sp)
    %sum = binary add i64 %a, %b
    %out = convert trunc i32 i64 %sum
    return i32 %out
}
