# The tag and the number beside it are read as one word. The test needs the tag,
# and only one way behind it needs the number. Read each from its own place.
function @number_or(%p : ptr, %other : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %word = load i64 %p
    %tag = convert trunc u8 i64 %word
    %is = cmp eq u8 %tag, 1
    branch %is, ^number, ^none

  block ^number:
    %up = binary ushr i64 %word, 32
    %n = convert trunc i32 i64 %up
    %r = binary add i32 %n, 1
    return i32 %r

  block ^none:
    return i32 %other
}
# Something else needs the whole word. One load is enough.
function @both(%p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %word = load i64 %p
    %tag = convert trunc u8 i64 %word
    %is = cmp eq u8 %tag, 1
    branch %is, ^number, ^none

  block ^number:
    store i64 %word, %q
    %up = binary ushr i64 %word, 32
    %n = convert trunc i32 i64 %up
    return i32 %n

  block ^none:
    return i32 0
}
# Nothing is cut out before the branch. A second load would only add work there.
function @only_later(%p : ptr, %which : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %word = load i64 %p
    %is = cmp eq i32 %which, 1
    branch %is, ^parts, ^none

  block ^parts:
    %low = convert trunc u8 i64 %word
    %l = convert zext i32 u8 %low
    %up = binary ushr i64 %word, 32
    %n = convert trunc i32 i64 %up
    %r = binary xor i32 %n, %l
    return i32 %r

  block ^none:
    return i32 0
}
function @main() -> i32 [role=entry] {
  slot $p : obj<8x8>
  slot $q : obj<8x8>
  block ^entry:
    %p = addr $p
    %q = addr $q
    %n = index i8 %p, 4
    store i32 1, %p
    store i32 41, %n
    %a = call i32 @number_or(%p, 9)
    %b = call i32 @both(%p, %q)
    %c = call i32 @only_later(%p, 1)
    store i32 2, %p
    %d = call i32 @number_or(%p, 9)
    %copy = load i64 %q
    %a1 = cmp eq i32 %a, 42
    %b1 = cmp eq i32 %b, 41
    %c1 = cmp eq i32 %c, 40
    %d1 = cmp eq i32 %d, 9
    %e1 = cmp eq i64 %copy, 176093659137
    %ab = binary and i1 %a1, %b1
    %cd = binary and i1 %c1, %d1
    %abcd = binary and i1 %ab, %cd
    %all = binary and i1 %abcd, %e1
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
