function @sink(%buf : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %v0 = load i64 %buf
    %p14 = index i64 %buf, 14
    %v14 = load i64 %p14
    %sum = binary add i64 %v0, %v14
    return i64 %sum
}

function @probe(
    %p : ptr,
    %a0 : i64, %a1 : i64, %a2 : i64, %a3 : i64, %a4 : i64, %a5 : i64,
    %a6 : i64, %a7 : i64, %a8 : i64, %a9 : i64, %a10 : i64, %a11 : i64,
    %out : ptr
) -> i64 [no_inline=yes] {
  slot $arr : obj<128x8>
  block ^entry:
    %p0 = load i64 %p
    %eq0 = cmp eq i64 %p0, 1
    %s1 = select i64 %eq0, 0, %a0

    %c0 = binary add i64 %a0, %a1
    %c1 = binary add i64 %a1, %a2
    %c2 = binary add i64 %a2, %a3
    %c3 = binary add i64 %a3, %a4
    %c4 = binary add i64 %a4, %a5
    %c5 = binary add i64 %a5, %a6
    %c6 = binary add i64 %a6, %a7
    %c7 = binary add i64 %a7, %a8
    %c8 = binary add i64 %a8, %a9
    %c9 = binary add i64 %a9, %a10
    %c10 = binary add i64 %a10, %a11
    %c11 = binary add i64 %a11, %a0

    %mix1 = binary add i64 %c9, %c10
    %mix = binary add i64 %mix1, %c11

    %p1a = index i64 %p, 1
    %p1 = load i64 %p1a
    %eq1 = cmp eq i64 %p1, 1
    %s2 = select i64 %eq1, 0, %a1

    %base = addr $arr
    store i64 %c0, %base
    %i1 = index i64 %base, 1
    store i64 %c1, %i1
    %i2 = index i64 %base, 2
    store i64 %c2, %i2
    %i3 = index i64 %base, 3
    store i64 %c3, %i3
    %i4 = index i64 %base, 4
    store i64 %c4, %i4
    %i5 = index i64 %base, 5
    store i64 %c5, %i5
    %i6 = index i64 %base, 6
    store i64 %c6, %i6
    %i7 = index i64 %base, 7
    store i64 %c7, %i7
    %i8 = index i64 %base, 8
    store i64 %c8, %i8
    %i9 = index i64 %base, 9
    store i64 %c9, %i9
    %i10 = index i64 %base, 10
    store i64 %c10, %i10
    %i11 = index i64 %base, 11
    store i64 %c11, %i11
    %i12 = index i64 %base, 12
    store i64 %mix, %i12
    %i13 = index i64 %base, 13
    store i64 %s1, %i13
    %i14 = index i64 %base, 14
    store i64 %s2, %i14
    %x0 = binary xor i64 %a0, %a1
    %i15 = index i64 %base, 15
    store i64 %x0, %i15

    %res = call i64 @sink(%base)
    store i64 %s1, %out
    %out1 = index i64 %out, 1
    store i64 %s2, %out1
    return i64 %res
}

function @main() -> i32 [role=entry] {
  slot $p : obj<16x8>
  slot $out : obj<16x8>
  block ^entry:
    %pb = addr $p
    store i64 1, %pb
    %p1 = index i64 %pb, 1
    store i64 1, %p1
    %ob = addr $out
    %tot = call i64 @probe(%pb, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, %ob)
    %s1 = load i64 %ob
    %o1 = index i64 %ob, 1
    %s2 = load i64 %o1
    %bad1 = cmp ne i64 %s1, 0
    %bad2 = cmp ne i64 %s2, 0
    %bad3 = cmp ne i64 %tot, 3
    %b12 = binary or i64 %bad1, %bad2
    %bad = binary or i64 %b12, %bad3
    %status = convert trunc i32 i64 %bad
    return i32 %status
}
