# The case 3 is reached through the table and from the start of the function.
# On the way from the start %x is still in the register of the first argument.
# On the way through the table that register holds the argument of @next, so
# %x has to be copied there before the call.
function @next(%k : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %m = binary mul i64 %k, 7
    %a = binary add i64 %m, 3
    %r = binary and i64 %a, 7
    return i64 %r
}
function @twice(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = binary mul i64 %x, 2
    return i64 %r
}
function @thrice(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = binary mul i64 %x, 3
    return i64 %r
}
function @run(%x : i64, %known : i64, %k : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp ne i64 %known, 0
    branch %c, ^same, ^ask
  block ^ask:
    %op = call i64 @next(%k)
    switch %op, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^same, 4:^a4, 5:^a5, 6:^a6
  block ^a0:
    %t0 = call i64 @twice(%x)
    %r0 = binary add i64 %t0, 1
    return i64 %r0
  block ^a1:
    %t1 = call i64 @thrice(%x)
    %r1 = binary add i64 %t1, 7
    return i64 %r1
  block ^a2:
    return i64 %x
  block ^same:
    %t3 = call i64 @twice(%x)
    %r3 = binary add i64 %t3, 9
    return i64 %r3
  block ^a4:
    %r4 = binary xor i64 %x, 5
    return i64 %r4
  block ^a5:
    %t5 = call i64 @thrice(%x)
    %r5 = binary sub i64 %t5, 1
    return i64 %r5
  block ^a6:
    %r6 = binary sub i64 %x, 77
    return i64 %r6
  block ^other:
    %r7 = binary shl i64 %x, 3
    return i64 %r7
}
function @main() -> i32 {
  block ^entry:
    %table = call i64 @run(1000, 0, 0)
    %start = call i64 @run(1000, 1, 0)
    %first = call i64 @run(1000, 0, 3)
    %c0 = cmp eq i64 %table, 2009
    %c1 = cmp eq i64 %start, 2009
    %c2 = cmp eq i64 %first, 2001
    %two = binary and i32 %c0, %c1
    %all = binary and i32 %two, %c2
    %r = binary xor i32 %all, 1
    return i32 %r
}
