# The end of a hash: %b has %a in it and %d has %c in it, so neither is left in the
# result. Then the last step of %a is not needed.
function @finish(%p : i64, %q : i64, %r : i64, %s : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary mul i64 %p, %q
    %b = binary xor i64 %r, %a
    %c = binary add i64 %q, %s
    %d = binary xor i64 %s, %c
    %ab = binary xor i64 %a, %b
    %abc = binary xor i64 %ab, %c
    %all = binary xor i64 %abc, %d
    return i64 %all
}
# Every term is there twice.
function @nothing(%p : i64, %q : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary xor i64 %p, %q
    %b = binary xor i64 %q, %p
    %all = binary xor i64 %a, %b
    return i64 %all
}
# No two terms are equal.
function @control(%p : i64, %q : i64, %r : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary mul i64 %p, %q
    %b = binary xor i64 %r, %a
    %all = binary xor i64 %b, %p
    return i64 %all
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %f = call i64 @finish(21, 5, 1000, 77)
    %n = call i64 @nothing(21, 5)
    %c = call i64 @control(21, 5, 1000)
    %f1 = cmp eq i64 %f, 933
    %n1 = cmp eq i64 %n, 0
    %c1 = cmp eq i64 %c, 916
    %fn = select i32 %f1, 0, 1
    %nn = select i32 %n1, 0, 2
    %cn = select i32 %c1, 0, 4
    %s1 = binary add i32 %fn, %nn
    %s2 = binary add i32 %s1, %cn
    return i32 %s2
}
