# Five values of the table and the comparison before it lead to ^same, and on
# each of these ways %x is still in the register of the first argument. The call
# there needs no copy, and neither do ^a0 and ^a1, which only the table reaches.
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
function @run(%x : i64, %known : i64, %op : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp ne i64 %known, 0
    branch %c, ^same, ^ask
  block ^ask:
    switch %op, ^other, 0:^a0, 1:^a1, 2:^same, 3:^same, 4:^a4, 5:^same, 6:^same, 7:^same
  block ^a0:
    %t0 = call i64 @twice(%x)
    %r0 = binary add i64 %t0, %x
    return i64 %r0
  block ^a1:
    %t1 = call i64 @thrice(%x)
    %r1 = binary sub i64 %t1, %x
    return i64 %r1
  block ^same:
    %t3 = call i64 @twice(%x)
    %r3 = binary xor i64 %t3, %x
    return i64 %r3
  block ^a4:
    %r4 = binary xor i64 %x, 5
    return i64 %r4
  block ^other:
    %r7 = binary shl i64 %x, 3
    return i64 %r7
}
# After a call the register holds something else on one of the ways, and the
# copy stays.
function @after(%x : i64, %known : i64, %op : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp ne i64 %known, 0
    branch %c, ^same, ^ask
  block ^ask:
    %n = call i64 @thrice(%op)
    switch %n, ^other, 0:^a0, 3:^same, 6:^a2, 9:^same, 12:^a4
  block ^a0:
    %r0 = binary add i64 %x, 1
    return i64 %r0
  block ^same:
    %t3 = call i64 @twice(%x)
    %r3 = binary xor i64 %t3, %x
    return i64 %r3
  block ^a2:
    %r2 = binary sub i64 %x, 9
    return i64 %r2
  block ^a4:
    %r4 = binary xor i64 %x, 5
    return i64 %r4
  block ^other:
    %r7 = binary shl i64 %x, 3
    return i64 %r7
}
function @main() -> i32 {
  block ^entry:
    %a = call i64 @run(100, 0, 3)
    %b = call i64 @run(100, 1, 0)
    %c = call i64 @run(100, 0, 0)
    %d = call i64 @run(100, 0, 1)
    %e = call i64 @after(100, 0, 3)
    %f = call i64 @after(100, 1, 0)
    %c0 = cmp eq i64 %a, 172
    %c1 = cmp eq i64 %b, 172
    %c2 = cmp eq i64 %c, 300
    %c3 = cmp eq i64 %d, 200
    %c4 = cmp eq i64 %e, 172
    %c5 = cmp eq i64 %f, 172
    %x0 = binary and i32 %c0, %c1
    %x1 = binary and i32 %c2, %c3
    %x2 = binary and i32 %c4, %c5
    %y0 = binary and i32 %x0, %x1
    %y1 = binary and i32 %y0, %x2
    %r = binary xor i32 %y1, 1
    return i32 %r
}
