# A switch over an enum has a case for every value there is, so its default
# says that nothing reaches it. A table then has no range to test.
function @seven(%x : u8, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^a3, 4:^a4, 5:^a5, 6:^a6
  block ^a0:
    %r0 = binary add i64 %y, 1
    return i64 %r0
  block ^a1:
    %r1 = binary mul i64 %y, 3
    return i64 %r1
  block ^a2:
    %r2 = binary xor i64 %y, 77
    return i64 %r2
  block ^a3:
    %r3 = binary shl i64 %y, 3
    return i64 %r3
  block ^a4:
    %r4 = binary sub i64 %y, 9
    return i64 %r4
  block ^a5:
    %r5 = binary and i64 %y, 6
    return i64 %r5
  block ^a6:
    %r6 = binary or i64 %y, 8
    return i64 %r6
  block ^other:
    unreachable
}
# Without a table, the last case is what is left after the others.
function @three(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 0:^a0, 1:^a1, 2:^a2
  block ^a0:
    %r0 = binary add i64 %y, 1
    return i64 %r0
  block ^a1:
    %r1 = binary mul i64 %y, 3
    return i64 %r1
  block ^a2:
    %r2 = binary xor i64 %y, 77
    return i64 %r2
  block ^other:
    unreachable
}
# Other values do occur here, below the cases and above them.
function @beside(%x : u32, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 100:^a0, 101:^a1, 102:^a2, 103:^a3, 104:^a4, 105:^a5, 106:^a6
  block ^a0:
    %r0 = binary add i64 %y, 1
    return i64 %r0
  block ^a1:
    %r1 = binary mul i64 %y, 3
    return i64 %r1
  block ^a2:
    %r2 = binary xor i64 %y, 77
    return i64 %r2
  block ^a3:
    %r3 = binary shl i64 %y, 3
    return i64 %r3
  block ^a4:
    %r4 = binary sub i64 %y, 9
    return i64 %r4
  block ^a5:
    %r5 = binary and i64 %y, 6
    return i64 %r5
  block ^a6:
    %r6 = binary or i64 %y, 8
    return i64 %r6
  block ^other:
    return i64 %y
}
# Here they can have the low half of a case.
function @wide(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^a3, 4:^a4, 5:^a5, 6:^a6
  block ^a0:
    %r0 = binary add i64 %y, 1
    return i64 %r0
  block ^a1:
    %r1 = binary mul i64 %y, 3
    return i64 %r1
  block ^a2:
    %r2 = binary xor i64 %y, 77
    return i64 %r2
  block ^a3:
    %r3 = binary shl i64 %y, 3
    return i64 %r3
  block ^a4:
    %r4 = binary sub i64 %y, 9
    return i64 %r4
  block ^a5:
    %r5 = binary and i64 %y, 6
    return i64 %r5
  block ^a6:
    %r6 = binary or i64 %y, 8
    return i64 %r6
  block ^other:
    return i64 %y
}
function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^next
  block ^next:
    %i = phi i64 [^entry: 0, ^next: %n]
    %h = phi i64 [^entry: 0, ^next: %h4]
    %x = convert trunc u8 i64 %i
    %r0 = call i64 @seven(%x, 50)
    %m0 = binary mul i64 %h, 31
    %h1 = binary add i64 %m0, %r0
    %z = binary umod i64 %i, 3
    %r1 = call i64 @three(%z, 50)
    %m1 = binary mul i64 %h1, 31
    %h2 = binary add i64 %m1, %r1
    %w = convert trunc u32 i64 %i
    %past = binary add u32 %w, 98
    %r2 = call i64 @beside(%past, 50)
    %m2 = binary mul i64 %h2, 31
    %h3 = binary add i64 %m2, %r2
    %far = binary mul i64 %i, 4294967296
    %r3 = call i64 @wide(%far, 50)
    %m3 = binary mul i64 %h3, 31
    %h4 = binary add i64 %m3, %r3
    %n = binary add i64 %i, 1
    %more = cmp ne i64 %n, 7
    branch %more, ^next, ^done
  block ^done:
    %wrong = cmp ne i64 %h4, 5009574054101172544
    %result = convert zext i32 i1 %wrong
    return i32 %result
}
