# A value that has at most one bit is that bit or zero. A load can say so, and a
# mask with one bit does.

# The byte is 0 or 1, and so is the opposite of it.
function @flip(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %b = load below 2 u8 %p
    %t = convert trunc i1 u8 %b
    %n = unary not i1 %t
    %r = convert zext u8 i1 %n
    store u8 %r, %p
    return void
}

# Any byte: only its lowest bit counts, and the others go.
function @flip_any(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %b = load u8 %p
    %t = convert trunc i1 u8 %b
    %n = unary not i1 %t
    %r = convert zext u8 i1 %n
    store u8 %r, %p
    return void
}

function @tested(%p : ptr, %q : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %b = load below 2 u8 %p
    %t = convert trunc i1 u8 %b
    store u8 9, %q
    branch %t, ^yes, ^no
  block ^yes:
    return i64 5
  block ^no:
    %v = load i64 %q
    return i64 %v
}

function @tested_any(%p : ptr, %q : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %b = load u8 %p
    %t = convert trunc i1 u8 %b
    store u8 9, %q
    branch %t, ^yes, ^no
  block ^yes:
    return i64 5
  block ^no:
    %v = load i64 %q
    return i64 %v
}

function @has(%x : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %b = binary and u32 %x, 4
    %c = cmp eq u32 %b, 4
    return i64 %c
}

function @lacks(%x : i8) -> i64 [no_inline=yes] {
  block ^entry:
    %b = binary and i8 %x, -128
    %c = cmp ne i8 %b, -128
    return i64 %c
}

# Two bits: one of them alone is neither all nor nothing.
function @has_both(%x : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %b = binary and u32 %x, 12
    %c = cmp eq u32 %b, 12
    return i64 %c
}

function @has_one(%x : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %b = binary and u32 %x, 12
    %c = cmp eq u32 %b, 4
    return i64 %c
}

function @main() -> i32 [role=entry] {
  slot $b : u8
  slot $w : i64
  block ^entry:
    %b = addr $b
    %w = addr $w
    store i64 0, $w
    store u8 1, $b
    call void @flip(%b)
    %v0 = load u8 $b
    %r0 = convert zext i64 u8 %v0
    call void @flip(%b)
    %v1 = load u8 $b
    %r1 = convert zext i64 u8 %v1
    %s1 = binary mul i64 %r0, 10
    %t1 = binary add i64 %s1, %r1
    store u8 6, $b
    call void @flip_any(%b)
    %v2 = load u8 $b
    %r2 = convert zext i64 u8 %v2
    store u8 7, $b
    call void @flip_any(%b)
    %v3 = load u8 $b
    %r3 = convert zext i64 u8 %v3
    %s2 = binary mul i64 %t1, 10
    %t2 = binary add i64 %s2, %r2
    %s3 = binary mul i64 %t2, 10
    %t3 = binary add i64 %s3, %r3
    %c0 = cmp eq i64 %t3, 110
    branch %c0, ^tests, ^bad0
  block ^bad0:
    return i32 1
  block ^tests:
    store u8 1, $b
    %a0 = call i64 @tested(%b, %w)
    store u8 0, $b
    %a1 = call i64 @tested(%b, %w)
    store u8 6, $b
    %a2 = call i64 @tested_any(%b, %w)
    store u8 7, $b
    %a3 = call i64 @tested_any(%b, %w)
    %u0 = binary mul i64 %a0, 1000
    %u1 = binary mul i64 %a1, 100
    %u2 = binary mul i64 %a2, 10
    %u3 = binary add i64 %u0, %u1
    %u4 = binary add i64 %u3, %u2
    %u5 = binary add i64 %u4, %a3
    %c1 = cmp eq i64 %u5, 5995
    branch %c1, ^bits, ^bad1
  block ^bad1:
    return i32 2
  block ^bits:
    %h0 = call i64 @has(6)
    %h1 = call i64 @has(11)
    %h2 = call i64 @lacks(-1)
    %h3 = call i64 @lacks(127)
    %h4 = call i64 @has_both(12)
    %h5 = call i64 @has_both(8)
    %h6 = call i64 @has_one(5)
    %h7 = call i64 @has_one(12)
    %k0 = binary shl i64 %h0, 7
    %k1 = binary shl i64 %h1, 6
    %k2 = binary shl i64 %h2, 5
    %k3 = binary shl i64 %h3, 4
    %k4 = binary shl i64 %h4, 3
    %k5 = binary shl i64 %h5, 2
    %k6 = binary shl i64 %h6, 1
    %m0 = binary or i64 %k0, %k1
    %m1 = binary or i64 %m0, %k2
    %m2 = binary or i64 %m1, %k3
    %m3 = binary or i64 %m2, %k4
    %m4 = binary or i64 %m3, %k5
    %m5 = binary or i64 %m4, %k6
    %m6 = binary or i64 %m5, %h7
    %c2 = cmp eq i64 %m6, 154
    branch %c2, ^good, ^bad2
  block ^bad2:
    return i32 3
  block ^good:
    return i32 0
}
