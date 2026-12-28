# The tag of an enum with nine variants is less than 9, and its load says so. Six
# of them have a case. With an entry for each of the other three, a table has an
# answer for every tag, and nothing has to compare the tag with its size.
function @loaded(%p : ptr, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = load below 9 u8 %p
    switch %x, ^other, 1:^a0, 2:^a1, 3:^a2, 4:^a3, 6:^a4, 7:^a5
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
  block ^other:
    %r6 = binary or i64 %y, 128
    return i64 %r6
}
# A parameter can state its limit too, and three bits are less than 8.
function @passed(%x : u8 [below=9], %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %wide = convert zext u32 u8 %x
    switch %wide, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^a3, 4:^a4, 5:^a5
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
  block ^other:
    %r6 = binary or i64 %y, 128
    return i64 %r6
}
function @masked(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %low = binary and i64 %x, 7
    switch %low, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^a3, 4:^a4, 5:^a5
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
  block ^other:
    %r6 = binary or i64 %y, 128
    return i64 %r6
}
# A table of 200 entries for six cases is no bargain.
function @far(%p : ptr, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = load below 200 u8 %p
    switch %x, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^a3, 4:^a4, 5:^a5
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
  block ^other:
    %r6 = binary or i64 %y, 128
    return i64 %r6
}

# What is less than 264 can be any byte once it is cut to one.
function @cut(%p : ptr, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %all = load below 264 u32 %p
    %x = convert trunc u8 u32 %all
    switch %x, ^other, 0:^a0, 1:^a1, 2:^a2, 3:^a3, 4:^a4, 5:^a5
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
  block ^other:
    %r6 = binary or i64 %y, 128
    return i64 %r6
}

global @tag : obj<8x8> [binding=internal] = {
  i64 0
}

function @main() -> i32 {
  block ^entry:
    %tag = addr @tag
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %h = phi i64 [^entry: 0, ^loop: %h5]
    %b = convert trunc u8 i64 %i
    %word = convert trunc u32 i64 %i
    store u32 %word, %tag
    %y = binary add i64 %i, 1000
    %r = call i64 @loaded(%tag, %y)
    %s = call i64 @passed(%b, %y)
    %up = binary add i64 %i, 800
    %t = call i64 @masked(%up, %y)
    %u = call i64 @far(%tag, %y)
    %h1 = binary mul i64 %h, 31
    %h2 = binary add i64 %h1, %r
    %h3 = binary mul i64 %h2, 31
    %h4 = binary add i64 %h3, %s
    %h6 = binary mul i64 %h4, 31
    %h7 = binary add i64 %h6, %t
    %h8 = binary mul i64 %h7, 31
    %h9 = binary add i64 %h8, %u
    %k = call i64 @cut(%tag, %y)
    %h10 = binary mul i64 %h9, 31
    %h5 = binary add i64 %h10, %k
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 9
    branch %more, ^loop, ^out
  block ^out:
    store u32 150, %tag
    %v = call i64 @far(%tag, 5)
    store u32 261, %tag
    %v1 = call i64 @cut(%tag, 5)
    store u32 200, %tag
    %v2 = call i64 @cut(%tag, 5)
    %v3 = binary shl i64 %v1, 8
    %v4 = binary shl i64 %v2, 16
    %v5 = binary add i64 %v3, %v4
    %v6 = binary add i64 %v5, %v
    %w = binary xor i64 %h5, %v6
    %f = binary ushr i64 %w, 32
    %g = binary xor i64 %w, %f
    %m = binary and i64 %g, 65535
    %ok = cmp eq i64 %m, 57130
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
