# A bounded search loop whose live-out result is an i128 must not create an
# i128 phi at -O1 (before wide-integer expansion runs at -O2+).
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

function @main() -> i32 {
  slot $buf : obj<4x1>

  block ^entry:
    %p0 = addr $buf
    store u8 10, %p0
    %p1 = index inbounds u8 %p0, 1
    store u8 66, %p1
    %p2 = index inbounds u8 %p0, 2
    store u8 20, %p2
    %p3 = index inbounds u8 %p0, 3
    store u8 30, %p3
    %found = call i64 @find_index(%p0, 66)
    %missing = call i64 @find_index(%p0, 99)
    %ok1 = cmp eq i64 %found, 1
    %ok2 = cmp eq i64 %missing, 999
    %ok = binary and i1 %ok1, %ok2
    %status = select i32 %ok, 0, 1
    return i32 %status
}
