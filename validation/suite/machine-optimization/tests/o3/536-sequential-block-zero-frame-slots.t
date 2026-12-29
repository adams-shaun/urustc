# Large sequential non-escaping slots in block 0 share stack frame space once
# the first slot's live range ends before the second begins. Slots whose live
# ranges overlap keep separate frame space.

function @side(%x : i64) -> void [no_inline=yes] {
  block ^entry:
    return void
}

function @seq_entry(%src1 : ptr, %src2 : ptr, %dst : ptr, %x : i64) -> i64 [no_inline=yes] {
  slot $a : obj<1024x8>
  slot $b : obj<1024x8>
  block ^entry:
    %pa = addr $a
    copyobj 1024x8 %src1, %pa
    %va = load i64 %pa
    call void @side(%x)
    %pb = addr $b
    copyobj 1024x8 %src2, %pb
    copyobj 1024x8 %pb, %dst
    %vb = load i64 %pb
    %sum = binary add i64 %va, %vb
    return i64 %sum
}

function @overlap_entry(%src1 : ptr, %src2 : ptr, %dst : ptr, %x : i64) -> i64 [no_inline=yes] {
  slot $a : obj<1024x8>
  slot $b : obj<1024x8>
  block ^entry:
    %pa = addr $a
    copyobj 1024x8 %src1, %pa
    call void @side(%x)
    %pb = addr $b
    copyobj 1024x8 %src2, %pb
    copyobj 1024x8 %pb, %dst
    %va = load i64 %pa
    %vb = load i64 %pb
    %sum = binary add i64 %va, %vb
    return i64 %sum
}

function @main() -> i32 [role=entry] {
  slot $s1 : obj<1024x8>
  slot $s2 : obj<1024x8>
  slot $dst : obj<1024x8>
  block ^entry:
    %p1 = addr $s1
    %p2 = addr $s2
    %pd = addr $dst
    zeroinit 1024x8 %p1
    zeroinit 1024x8 %p2
    store i64 17, %p1
    store i64 25, %p2
    %r1 = call i64 @seq_entry(%p1, %p2, %pd, 1)
    %d1 = load i64 %pd
    %r2 = call i64 @overlap_entry(%p1, %p2, %pd, 2)
    %ok1 = cmp eq i64 %r1, 42
    %ok2 = cmp eq i64 %d1, 25
    %ok3 = cmp eq i64 %r2, 42
    %a = binary and i1 %ok1, %ok2
    %all = binary and i1 %a, %ok3
    %z = convert zext i32 i1 %all
    %res = binary sub i32 1, %z
    return i32 %res
}
