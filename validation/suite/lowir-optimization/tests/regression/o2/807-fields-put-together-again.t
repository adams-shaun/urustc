# Parts of a word that lie where they were are the word with a mask.

# The address in a table of a video chip: 0x2000 and the low twelve bits, which
# the source names by their meaning.
function @address(%x : u16) -> u16 [no_inline=yes] {
  block ^entry:
    %table = binary and u16 %x, 3072
    %base = binary add u16 %table, 8192
    %r = binary ushr u16 %x, 5
    %rb = convert trunc u8 u16 %r
    %row = binary and u8 %rb, 31
    %rw = convert zext u16 u8 %row
    %line = binary mul u16 %rw, 32
    %a = binary add u16 %base, %line
    %cb = convert trunc u8 u16 %x
    %col = binary and u8 %cb, 31
    %cw = convert zext u16 u8 %col
    %b = binary add u16 %a, %cw
    return u16 %b
}

# Both parts move by the same distance.
function @down(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %a = binary ushr u32 %x, 4
    %low = binary and u32 %a, 15
    %b = binary ushr u32 %x, 8
    %c = binary and u32 %b, 15
    %high = binary shl u32 %c, 4
    %r = binary or u32 %high, %low
    return u32 %r
}

# A narrow word becomes a wide one.
function @widened(%x : u16) -> i64 [no_inline=yes] {
  block ^entry:
    %l = binary and u16 %x, 255
    %lw = convert zext i64 u16 %l
    %h = binary ushr u16 %x, 8
    %hw = convert zext i64 u16 %h
    %high = binary shl i64 %hw, 8
    %r = binary xor i64 %high, %lw
    return i64 %r
}

# Four bits are in both parts. The sum counts them twice.
function @twice(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %a = binary and u32 %x, 255
    %b = binary and u32 %x, 4080
    %r = binary add u32 %a, %b
    return u32 %r
}

# One part stays and the other one moves.
function @packed(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %a = binary and u32 %x, 15
    %b = binary ushr u32 %x, 4
    %c = binary and u32 %b, 240
    %r = binary or u32 %a, %c
    return u32 %r
}

# The upper half of a word is gone once it is cut. Move it first.
function @upper(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %a = binary ushr i64 %x, 32
    %ac = convert trunc u32 i64 %a
    %low = binary and u32 %ac, 255
    %b = binary ushr i64 %x, 32
    %bc = convert trunc u32 i64 %b
    %high = binary and u32 %bc, 65280
    %r = binary or u32 %low, %high
    return u32 %r
}

# The shift copies the sign, so its result is more than the word moved down.
function @signed(%x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %a = binary shr i32 %x, 24
    %b = binary shl i32 %a, 24
    %c = binary and i32 %x, 255
    %r = binary or i32 %b, %c
    return i32 %r
}

function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^c0
  block ^c0:
    %r0 = call u16 @address(0)
    %t0 = cmp eq u16 %r0, 8192
    branch %t0, ^c1, ^bad0
  block ^bad0:
    return i32 1
  block ^c1:
    %r1 = call u16 @address(65535)
    %t1 = cmp eq u16 %r1, 12287
    branch %t1, ^c2, ^bad1
  block ^bad1:
    return i32 2
  block ^c2:
    %r2 = call u16 @address(4660)
    %t2 = cmp eq u16 %r2, 8756
    branch %t2, ^c3, ^bad2
  block ^bad2:
    return i32 3
  block ^c3:
    %r3 = call u16 @address(43981)
    %t3 = cmp eq u16 %r3, 11213
    branch %t3, ^c4, ^bad3
  block ^bad3:
    return i32 4
  block ^c4:
    %r4 = call u32 @down(0)
    %t4 = cmp eq u32 %r4, 0
    branch %t4, ^c5, ^bad4
  block ^bad4:
    return i32 5
  block ^c5:
    %r5 = call u32 @down(4294967295)
    %t5 = cmp eq u32 %r5, 255
    branch %t5, ^c6, ^bad5
  block ^bad5:
    return i32 6
  block ^c6:
    %r6 = call u32 @down(305419896)
    %t6 = cmp eq u32 %r6, 103
    branch %t6, ^c7, ^bad6
  block ^bad6:
    return i32 7
  block ^c7:
    %r7 = call i64 @widened(0)
    %t7 = cmp eq i64 %r7, 0
    branch %t7, ^c8, ^bad7
  block ^bad7:
    return i32 8
  block ^c8:
    %r8 = call i64 @widened(65535)
    %t8 = cmp eq i64 %r8, 65535
    branch %t8, ^c9, ^bad8
  block ^bad8:
    return i32 9
  block ^c9:
    %r9 = call i64 @widened(32769)
    %t9 = cmp eq i64 %r9, 32769
    branch %t9, ^c10, ^bad9
  block ^bad9:
    return i32 10
  block ^c10:
    %r10 = call u32 @twice(0)
    %t10 = cmp eq u32 %r10, 0
    branch %t10, ^c11, ^bad10
  block ^bad10:
    return i32 11
  block ^c11:
    %r11 = call u32 @twice(4294967295)
    %t11 = cmp eq u32 %r11, 4335
    branch %t11, ^c12, ^bad11
  block ^bad11:
    return i32 12
  block ^c12:
    %r12 = call u32 @twice(305419896)
    %t12 = cmp eq u32 %r12, 1768
    branch %t12, ^c13, ^bad12
  block ^bad12:
    return i32 13
  block ^c13:
    %r13 = call u32 @packed(4294967295)
    %t13 = cmp eq u32 %r13, 255
    branch %t13, ^c14, ^bad13
  block ^bad13:
    return i32 14
  block ^c14:
    %r14 = call u32 @packed(305419896)
    %t14 = cmp eq u32 %r14, 104
    branch %t14, ^c15, ^bad14
  block ^bad14:
    return i32 15
  block ^c15:
    %r15 = call u32 @upper(1311768467463790320)
    %t15 = cmp eq u32 %r15, 22136
    branch %t15, ^c16, ^bad15
  block ^bad15:
    return i32 16
  block ^c16:
    %r16 = call u32 @upper(-1)
    %t16 = cmp eq u32 %r16, 65535
    branch %t16, ^c17, ^bad16
  block ^bad16:
    return i32 17
  block ^c17:
    %r17 = call i32 @signed(-2)
    %t17 = cmp eq i32 %r17, -16776962
    branch %t17, ^c18, ^bad17
  block ^bad17:
    return i32 18
  block ^c18:
    %r18 = call i32 @signed(305419896)
    %t18 = cmp eq i32 %r18, 301990008
    branch %t18, ^good, ^bad18
  block ^bad18:
    return i32 19
  block ^good:
    return i32 0
}
