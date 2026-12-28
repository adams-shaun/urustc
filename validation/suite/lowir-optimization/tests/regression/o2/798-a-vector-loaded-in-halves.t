# A vector is copied through a variable of its own, two words at a time, and
# used from there. The words lie next to each other in memory, so one load can
# take both.
global @words : obj<24x8> = {
  i64 361554620511682944
  i64 -9220547357005414272
  i64 -9187201952524336639
}

function @signs(%p : ptr) -> i64 [no_inline=yes] {
  slot $copy : obj<16x16>
  block ^entry:
    %to = addr $copy
    %low = load i64 %p
    store i64 %low, %to
    %q = index i8 %p, 8
    %high = load i64 %q
    %t = index i8 %to, 8
    store i64 %high, %t
    %v = load v128 %to
    %m = vector pmovmskb %v
    %r = convert zext i64 i32 %m
    return i64 %r
}

# The second word first, and both changed before the vector is read. It still
# has the values that were loaded.
function @signs_before(%p : ptr) -> i64 [no_inline=yes] {
  slot $copy : obj<16x16>
  block ^entry:
    %to = addr $copy
    %q = index i8 %p, 8
    %high = load i64 %q
    %low = load i64 %p
    store i64 0, %p
    store i64 0, %q
    store i64 %low, %to
    %t = index i8 %to, 8
    store i64 %high, %t
    %v = load v128 %to
    %m = vector pmovmskb %v
    %r = convert zext i64 i32 %m
    return i64 %r
}

# The second word is loaded after a write that may change it.
function @signs_between(%p : ptr, %other : ptr) -> i64 [no_inline=yes] {
  slot $copy : obj<16x16>
  block ^entry:
    %to = addr $copy
    %low = load i64 %p
    store i64 -1, %other
    %q = index i8 %p, 8
    %high = load i64 %q
    store i64 %low, %to
    %t = index i8 %to, 8
    store i64 %high, %t
    %v = load v128 %to
    %m = vector pmovmskb %v
    %r = convert zext i64 i32 %m
    return i64 %r
}

# A word lies between the two.
function @signs_apart(%p : ptr) -> i64 [no_inline=yes] {
  slot $copy : obj<16x16>
  block ^entry:
    %to = addr $copy
    %low = load i64 %p
    %q = index i8 %p, 16
    %high = load i64 %q
    store i64 %low, %to
    %t = index i8 %to, 8
    store i64 %high, %t
    %v = load v128 %to
    %m = vector pmovmskb %v
    %r = convert zext i64 i32 %m
    return i64 %r
}

function @main() -> i64 [binding=strong] {
  block ^entry:
    %p = addr @words
    %q = index i8 %p, 8
    %a = call i64 @signs(%p)
    %b = call i64 @signs_apart(%p)
    %c = call i64 @signs_between(%p, %q)
    %d = call i64 @signs_before(%p)
    %e = call i64 @signs(%p)
    %a1 = cmp eq i64 %a, 33573
    %b1 = cmp eq i64 %b, 61477
    %c1 = cmp eq i64 %c, 65317
    %d1 = cmp eq i64 %d, 65317
    %e1 = cmp eq i64 %e, 0
    %ab = binary and i64 %a1, %b1
    %cd = binary and i64 %c1, %d1
    %abcd = binary and i64 %ab, %cd
    %all = binary and i64 %abcd, %e1
    %bad = cmp eq i64 %all, 0
    return i64 %bad
}
