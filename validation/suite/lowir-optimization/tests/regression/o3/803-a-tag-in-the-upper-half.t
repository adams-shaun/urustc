# A small result is one word: the tag in the upper half, the value or the error
# in the lower one. A tag of 99 says that there is a value. A function that is
# copied into its caller makes such a word on each of its paths, and the caller
# takes the tag out of it again to learn which path it was.
function @token(%at : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %word = load i64 %at
    return i64 %word
}

# One path has the word of a call, whose tag was just found not to be 99. The
# other one makes a word with the tag 99.
function @eat(%at : ptr, %kind : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @token(%at)
    %rh = binary ushr i64 %r, 32
    %rt = convert trunc u8 i64 %rh
    %rc = cmp eq u8 %rt, 99
    branch %rc, ^good, ^join
  block ^good:
    %p = convert trunc u8 i64 %r
    %is = cmp eq u8 %kind, %p
    %z = convert zext i64 i1 %is
    %made = binary or i64 %z, 425201762304
    jump ^join
  block ^join:
    %w = phi i64 [^entry: %r, ^good: %made]
    %h = binary ushr i64 %w, 32
    %t = convert trunc u8 i64 %h
    %c = cmp eq u8 %t, 99
    branch %c, ^ok, ^error
  block ^ok:
    %found = convert trunc i1 i64 %w
    %n = select i64 %found, 1, 2
    return i64 %n
  block ^error:
    %code = convert trunc u32 i64 %w
    %wide = convert zext i64 u32 %code
    %e = binary add i64 %wide, 100
    return i64 %e
}

# The word of one path is a constant. Its tag is 5, and the lower half is 99.
# Both ways after the test use the upper half, and one the whole word.
function @constant(%at : ptr, %kind : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %none = cmp eq i32 %kind, 0
    branch %none, ^join, ^some
  block ^some:
    %v = load u32 %at
    %z = convert zext i64 u32 %v
    %made = binary or i64 %z, 425201762304
    jump ^join
  block ^join:
    %w = phi i64 [^entry: 21474836579, ^some: %made]
    %h = binary ushr i64 %w, 32
    %t = convert trunc u8 i64 %h
    %c = cmp eq u8 %t, 99
    branch %c, ^ok, ^error
  block ^ok:
    %p = convert trunc u32 i64 %w
    %wide = convert zext i64 u32 %p
    %n = binary add i64 %wide, %h
    return i64 %n
  block ^error:
    call void @note(%at)
    %m = binary add i64 %w, %h
    return i64 %m
}

function @note(%at : ptr) -> void [no_inline=yes] {
  block ^entry:
    store volatile i64 0, %at
    return void
}

# The payload is as wide as the word, so it can change the tag.
function @open(%at : ptr, %kind : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %none = cmp eq i32 %kind, 0
    branch %none, ^join, ^some
  block ^some:
    %v = load i64 %at
    %made = binary or i64 %v, 4294967296
    jump ^join
  block ^join:
    %w = phi i64 [^entry: 425201762304, ^some: %made]
    %h = binary ushr i64 %w, 32
    %t = convert trunc u8 i64 %h
    %c = cmp eq u8 %t, 99
    branch %c, ^ok, ^error
  block ^ok:
    call void @note(%at)
    return i64 3
  block ^error:
    return i64 4
}

function @main() -> i32 {
  slot $word : i64

  block ^entry:
    %s = addr $word
    store i64 425201762311, %s
    %a = call i64 @eat(%s, 7)
    %b = call i64 @eat(%s, 8)
    store i64 8589934595, %s
    %c = call i64 @eat(%s, 3)
    %d = call i64 @constant(%s, 1)
    %e = call i64 @constant(%s, 0)
    store i64 8589934595, %s
    %f = call i64 @open(%s, 1)
    store i64 420906795008, %s
    %g = call i64 @open(%s, 1)
    %h = call i64 @open(%s, 0)
    %a1 = binary xor i64 %a, 1
    %b1 = binary xor i64 %b, 2
    %c1 = binary xor i64 %c, 103
    %d1 = binary xor i64 %d, 102
    %e1 = binary xor i64 %e, 21474836584
    %f1 = binary xor i64 %f, 4
    %g1 = binary xor i64 %g, 3
    %h1 = binary xor i64 %h, 3
    %o1 = binary or i64 %a1, %b1
    %o2 = binary or i64 %c1, %d1
    %o3 = binary or i64 %e1, %f1
    %o4 = binary or i64 %g1, %h1
    %o5 = binary or i64 %o1, %o2
    %o6 = binary or i64 %o3, %o4
    %o7 = binary or i64 %o5, %o6
    %ok = cmp eq i64 %o7, 0
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
