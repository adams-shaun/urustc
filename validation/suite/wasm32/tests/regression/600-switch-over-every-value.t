target wasm32 1

# A switch over an enum has a case for every value there is, so its default
# says that nothing reaches it. `br_table` has an entry for the values outside
# in any case, so an `i32` selector is not tested before.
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
# Here they can have the low half of a case, which is all that the table sees.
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
