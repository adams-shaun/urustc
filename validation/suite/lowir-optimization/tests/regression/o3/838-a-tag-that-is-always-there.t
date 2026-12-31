# Each byte comes back from an inlined reader as one word: the byte above a tag
# that is always 1. Without the test of the tag, the loop counts whole vectors.
function @spaces(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %none = cmp eq i64 %n, 0
    branch %none, ^end, ^next

  block ^next:
    %i = phi i64 [^entry: 0, ^some: %i1]
    %count = phi i64 [^entry: 0, ^some: %count1]
    %at = index inbounds u8 %p, %i
    %byte = load u8 %at
    %wide = convert zext i64 u8 %byte
    %up = binary shl i64 %wide, 16
    %word = binary or i64 %up, 256
    %down = binary ushr i64 %word, 8
    %tag = convert trunc u8 i64 %down
    branch %tag, ^some, ^end

  block ^some:
    %space = cmp eq u8 %byte, 32
    %count1 = binary add i64 %count, %space
    %i1 = binary add i64 %i, 1
    %done = cmp uge i64 %i1, %n
    branch %done, ^end, ^next

  block ^end:
    %r = phi i64 [^entry: 0, ^next: %count, ^some: %count1]
    return i64 %r
}
# A part has the sign of its own type.
function @below_zero(%x : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %up = binary shl i64 %x, 16
    %word = binary or i64 %up, 65024
    %down = binary ushr i64 %word, 8
    %part = convert trunc i8 i64 %down
    %r = convert sext i32 i8 %part
    return i32 %r
}
# The number reaches into the part. Only one of its bits is known.
function @mixed(%x : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %up = binary shl i64 %x, 10
    %word = binary or i64 %up, 256
    %down = binary ushr i64 %word, 8
    %part = convert trunc u8 i64 %down
    %r = convert zext i32 u8 %part
    return i32 %r
}
function @main() -> i32 [role=entry] {
  # to be or not to be, that is the question
  slot $text : obj<40x8>
  block ^entry:
    %p = addr $text
    %p1 = index i8 %p, 8
    %p2 = index i8 %p, 16
    %p3 = index i8 %p, 24
    %p4 = index i8 %p, 32
    store i64 8245845062548746100, %p
    store i64 2337214414369812000, %p1
    store i64 8386098829105849698, %p2
    store i64 2334386829831399712, %p3
    store i64 7957695015460107633, %p4
    %a = call i64 @spaces(%p, 37)
    %b = call i64 @spaces(%p, 6)
    %c = call i64 @spaces(%p, 0)
    %d = call i32 @below_zero(77)
    %e = call i32 @mixed(5)
    %a1 = cmp eq i64 %a, 9
    %b1 = cmp eq i64 %b, 2
    %c1 = cmp eq i64 %c, 0
    %d1 = cmp eq i32 %d, -2
    %e1 = cmp eq i32 %e, 21
    %bc = binary and i1 %b1, %c1
    %de = binary and i1 %d1, %e1
    %bcde = binary and i1 %bc, %de
    %all = binary and i1 %bcde, %a1
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
