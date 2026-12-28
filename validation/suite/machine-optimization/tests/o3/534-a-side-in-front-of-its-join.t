# `adjust` changes a number only when it is negative, which a compiler guesses
# to happen about three times in ten. In front of the join, the side costs one
# taken branch when it is skipped and none when it runs. Behind the return, it
# costs two taken branches when it runs and never falls through.
function @adjust(%a : i64, %p : ptr, %q : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %negative = cmp lt i64 %a, 0
    branch %negative, ^side, ^join
  block ^side:
    %x = load i64 %p
    %y = binary xor i64 %x, %a
    store i64 %y, %p
    %z = binary mul i64 %y, %a
    store i64 %z, %q
    jump ^join
  block ^join:
    %r = phi i64 [^entry: %a, ^side: %y]
    %l = load i64 %q
    %s = binary add i64 %l, %r
    store i64 %s, %q
    return i64 %s
}

global @cells : obj<16x8> [binding=internal] = {
  i64 40
  i64 2
}

function @main() -> i32 {
  block ^entry:
    %p = addr @cells
    %q = index u8 %p, 8
    %a = call i64 @adjust(5, %p, %q)
    %b = call i64 @adjust(-3, %p, %q)
    %x = load i64 %p
    %s = binary mul i64 %a, 1000
    %t = binary add i64 %s, %b
    %u = binary add i64 %t, %x
    %ok = cmp eq i64 %u, 7043
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
