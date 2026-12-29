# A shift by a constant works in memory, as an addition does. What moves in from
# above has to be the memory's own bits.
function @left8(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load u8 %p
    %r = binary shl u8 %v, 1
    store u8 %r, %p
    return void
}
function @left16(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load u16 %p
    %r = binary shl u16 %v, 3
    store u16 %r, %p
    return void
}
function @left32(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load u32 %p
    %r = binary shl u32 %v, 31
    store u32 %r, %p
    return void
}
function @left64(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    %r = binary shl i64 %v, 40
    store i64 %r, %p
    return void
}
function @down8(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load u8 %p
    %r = binary ushr u8 %v, 1
    store u8 %r, %p
    return void
}
function @down64(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    %r = binary ushr i64 %v, 63
    store i64 %r, %p
    return void
}
function @sign8(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load i8 %p
    %r = binary shr i8 %v, 2
    store i8 %r, %p
    return void
}
function @sign16(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load i16 %p
    %r = binary shr i16 %v, 15
    store i16 %r, %p
    return void
}
function @sign32(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load i32 %p
    %r = binary shr i32 %v, 5
    store i32 %r, %p
    return void
}

# The upper half of the word moves into the byte that is stored.
function @from_above(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load u32 %p
    %r = binary ushr u32 %v, 4
    %b = convert trunc u8 u32 %r
    store u8 %b, %p
    return void
}
# The distance is known only at run time and needs its register.
function @by(%p : ptr, %k : u32) -> void [no_inline=yes] {
  block ^entry:
    %v = load u32 %p
    %r = binary shl u32 %v, %k
    store u32 %r, %p
    return void
}
# The value from before the store is needed as well.
function @both(%p : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %v = load u32 %p
    %r = binary shl u32 %v, 1
    store u32 %r, %p
    return u32 %v
}

function @main() -> i32 {
  slot $w : i64
  block ^entry:
    %p = addr $w
    jump ^c0
  block ^c0:
    store i64 -1017017724017666168, $w
    call void @left8(%p)
    %r0 = load i64 $w
    %t0 = cmp eq i64 %r0, -1017017724017666288
    branch %t0, ^c1, ^bad0
  block ^bad0:
    return i32 1
  block ^c1:
    store i64 -1017017724017666168, $w
    call void @left16(%p)
    %r1 = load i64 $w
    %t1 = cmp eq i64 %r1, -1017017724017656768
    branch %t1, ^c2, ^bad1
  block ^bad1:
    return i32 2
  block ^c2:
    store i64 -1017017724017666168, $w
    call void @left32(%p)
    %r2 = load i64 $w
    %t2 = cmp eq i64 %r2, -1017017727065260032
    branch %t2, ^c3, ^bad2
  block ^bad2:
    return i32 3
  block ^c3:
    store i64 -1017017724017666168, $w
    call void @left64(%p)
    %r3 = load i64 $w
    %t3 = cmp eq i64 %r3, -6442531208348827648
    branch %t3, ^c4, ^bad3
  block ^bad3:
    return i32 4
  block ^c4:
    store i64 -1017017724017666168, $w
    call void @down8(%p)
    %r4 = load i64 $w
    %t4 = cmp eq i64 %r4, -1017017724017666236
    branch %t4, ^c5, ^bad4
  block ^bad4:
    return i32 5
  block ^c5:
    store i64 -1017017724017666168, $w
    call void @down64(%p)
    %r5 = load i64 $w
    %t5 = cmp eq i64 %r5, 1
    branch %t5, ^c6, ^bad5
  block ^bad5:
    return i32 6
  block ^c6:
    store i64 -1017017724017666168, $w
    call void @sign8(%p)
    %r6 = load i64 $w
    %t6 = cmp eq i64 %r6, -1017017724017666078
    branch %t6, ^c7, ^bad6
  block ^bad6:
    return i32 7
  block ^c7:
    store i64 -1017017724017666168, $w
    call void @sign16(%p)
    %r7 = load i64 $w
    %t7 = cmp eq i64 %r7, -1017017724017639425
    branch %t7, ^c8, ^bad7
  block ^bad7:
    return i32 8
  block ^c8:
    store i64 -1017017724017666168, $w
    call void @sign32(%p)
    %r8 = load i64 $w
    %t8 = cmp eq i64 %r8, -1017017722809273156
    branch %t8, ^c9, ^bad8
  block ^bad8:
    return i32 9
  block ^c9:
    store i64 -1017017724017666168, $w
    call void @from_above(%p)
    %r9 = load i64 $w
    %t9 = cmp eq i64 %r9, -1017017724017666184
    branch %t9, ^c10, ^bad9
  block ^bad9:
    return i32 10
  block ^c10:
    store i64 -1017017724017666168, $w
    call void @by(%p, 9)
    %r10 = load i64 $w
    %t10 = cmp eq i64 %r10, -1017017725770330112
    branch %t10, ^c11, ^bad10
  block ^bad10:
    return i32 11
  block ^c11:
    store i64 -1017017724017666168, $w
    %old = call u32 @both(%p)
    %r11 = load i64 $w
    %t11 = cmp eq i64 %r11, -1017017725265039600
    branch %t11, ^last, ^bad11
  block ^bad11:
    return i32 12
  block ^last:
    %o = cmp eq u32 %old, 3047593864
    branch %o, ^good, ^bad
  block ^bad:
    return i32 99
  block ^good:
    return i32 0
}
