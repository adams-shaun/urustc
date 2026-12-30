# A private object slot written only by a few scalar stores (such as an
# Option::<Large>::None discriminant, once a dead unwind handler is stripped)
# forwards those stores directly to the CopyObject destination instead of
# copying thousands of uninitialized bytes.

declare function @resume_ex(%e : ptr) -> void [return=noreturn]

function @noop_init(%p : ptr) -> void [binding=internal] {
  block ^entry:
    store i64 0, %p
    return void
}

function @drop_big(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    store i64 0, %p
    return void
}

function @read_cx(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %tagp = index inbounds u8 %p, 24
    %tag = load i64 %tagp
    %xp = index inbounds u8 %p, 5312
    %x = load i64 %xp
    %sum = binary add i64 %tag, %x
    return i64 %sum
}

function @sparse_after_eh_strip(%x : i64) -> i64 [no_inline=yes] {
  slot $cx : obj<5320x8>
  slot $none : obj<5288x8>
  slot $vec : obj<8x8>
  slot $ex : ptr

  block ^entry:
    store i64 17, $none
    eh_cleanup ^land
    %vp = addr $vec
    call void @noop_init(%vp)
    eh_end
    %cxp = addr $cx
    %xp = index inbounds u8 %cxp, 5312
    store i64 %x, %xp
    %ep = index inbounds u8 %cxp, 24
    copyobj 5288x8 $none, %ep
    %r = call i64 @read_cx(%cxp)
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

function @sparse_nonzero_offset(%dst : ptr) -> void [no_inline=yes] {
  slot $none : obj<5264x8>

  block ^entry:
    %np = addr $none
    %tag = index inbounds u8 %np, 5184
    store i32 2, %tag
    copyobj 5264x8 $none, %dst
    return void
}

function @cross_block_write_keeps_copy(%dst : ptr, %cond : i1) -> void [no_inline=yes] {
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

function @misaligned_copy_keeps_copy(%dst : ptr) -> void [no_inline=yes] {
  slot $s : obj<5264x8>

  block ^entry:
    store i64 9, $s
    copyobj 5264x1 $s, %dst
    return void
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<5264x8>

  block ^entry:
    %a = call i64 @sparse_after_eh_strip(25)
    %bp = addr $buf
    call void @sparse_nonzero_offset(%bp)
    %tp = index inbounds u8 %bp, 5184
    %t = load i32 %tp
    %t64 = convert zext i64 i32 %t
    call void @cross_block_write_keeps_copy(%bp, 1)
    %c0 = load i64 %bp
    %cp = index inbounds u8 %bp, 8
    %c1 = load i64 %cp
    call void @misaligned_copy_keeps_copy(%bp)
    %m0 = load i64 %bp
    %s1 = binary add i64 %a, %t64
    %s2 = binary add i64 %s1, %c0
    %s3 = binary add i64 %s2, %c1
    %s4 = binary add i64 %s3, %m0
    %out = convert trunc i32 i64 %s4
    return i32 %out
}
