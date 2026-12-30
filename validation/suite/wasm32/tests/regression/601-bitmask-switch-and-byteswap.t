target wasm32 1

# Two-target dense switches over a span under 64 lower to a single branchless
# bitmask test instead of an indirect br_table, and 16/32/64-bit byte swaps
# use rotate / parallel-butterfly ops instead of byte-by-byte shift loops.

function @single_target(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, 0:^yes, 1:^yes, 2:^yes, 4:^yes, 5:^yes, 7:^yes, 8:^yes, 9:^yes, 10:^yes
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @explicit_fallback(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, 0:^yes, 1:^yes, 2:^yes, 3:^yes, 4:^yes, 5:^yes, 6:^no, 7:^yes, 8:^yes, 9:^yes, 10:^yes
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @signed_negative(%x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, -5:^yes, -3:^yes, -1:^yes
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @wide_span(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, 2:^yes, 10:^yes, 35:^yes, 42:^yes, 60:^yes
  block ^yes:
    return i32 7
  block ^no:
    return i32 3
}

function @every_two(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^dead, 0:^a, 1:^b, 2:^a, 3:^b, 4:^a, 5:^a, 6:^b, 7:^a
  block ^a:
    return i32 11
  block ^b:
    return i32 22
  block ^dead:
    unreachable
}

function @swap16(%x : u16) -> u16 [no_inline=yes] {
  block ^entry:
    %r = unary bswap u16 %x
    return u16 %r
}

function @swap32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = unary bswap u32 %x
    return u32 %r
}

function @swap64(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = unary bswap i64 %x
    return i64 %r
}
