# The rest of a division by ten is less than ten, so an index that it is needs
# no test against a table of ten. Bits do not say that: nine and fifteen have
# the same highest one.
global @digits : obj<10x1> [binding=internal] = {
  u8 48
  u8 49
  u8 50
  u8 51
  u8 52
  u8 53
  u8 54
  u8 55
  u8 56
  u8 57
}
declare function @fail() -> void [return=noreturn]

function @digit(%n : i64) -> u8 [no_inline=yes] {
  block ^entry:
    %rest = binary umod i64 %n, 10
    %in = cmp ult i64 %rest, 10
    branch %in, ^read, ^out
  block ^read:
    %at = index u8 @digits, %rest
    %c = load u8 %at
    return u8 %c
  block ^out:
    call void @fail()
    unreachable
}

# From nine down to zero: a difference is in a range too, if it cannot wrap.
function @from_the_end(%n : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %rest = binary umod u32 %n, 10
    %left = binary sub u32 9, %rest
    %in = cmp ult u32 %left, 10
    branch %in, ^read, ^out
  block ^read:
    %wide = convert zext i64 u32 %left
    %at = index u8 @digits, %wide
    %c = load u8 %at
    return u8 %c
  block ^out:
    call void @fail()
    unreachable
}

# 16128 + 4 * a + b is at least 16128 and too small to wrap in 16 bits. Without
# the test, only the low bits of the sum are read, and 16128 has none of them.
function @in_the_palette(%a : u8, %b : u8, %from : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %wa = convert zext u16 u8 %a
    %wb = convert zext u16 u8 %b
    %four = binary mul u16 %wa, 4
    %base = binary add u16 %four, 16128
    %place = binary add u16 %base, %wb
    %below = cmp ult u16 %place, 16128
    branch %below, ^other, ^palette
  block ^palette:
    %low = binary and u16 %place, 31
    %wide = convert zext i64 u16 %low
    %at = index u8 %from, %wide
    %c = load u8 %at
    return u8 %c
  block ^other:
    call void @fail()
    unreachable
}

# What the branch before says of a number says something of what is computed
# from it: from 192 up, (c - 192) >> 3 is less than eight.
function @past_a_test(%c : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %high = cmp uge u8 %c, 192
    branch %high, ^more, ^less
  block ^more:
    %low = binary sub u8 %c, 192
    %part = binary ushr u8 %low, 3
    %in = cmp ult u8 %part, 8
    branch %in, ^read, ^out
  block ^read:
    %wide = convert zext i64 u8 %part
    %at = index u8 @digits, %wide
    %d = load u8 %at
    return u8 %d
  block ^out:
    call void @fail()
    unreachable
  block ^less:
    return u8 0
}

# %last is what %x was a round ago. That %x is less than five now says nothing
# of it: the test must stay.
function @a_round_ago(%n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^on: %next]
    %last = phi i64 [^entry: 0, ^on: %x]
    %sum = phi i64 [^entry: 0, ^on: %more]
    %five = binary mul i64 %i, 5
    %x = binary umod i64 %five, 7
    %small = cmp ult i64 %x, 5
    branch %small, ^test, ^on
  block ^test:
    %was = binary add i64 %last, 1
    %few = cmp ult i64 %was, 6
    branch %few, ^count, ^on
  block ^count:
    jump ^on
  block ^on:
    %step = phi i64 [^loop: 0, ^test: 100, ^count: 1]
    %more = binary add i64 %sum, %step
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, %n
    branch %again, ^loop, ^end
  block ^end:
    return i64 %more
}

# A sum that may wrap can be anything. So can a signed rest be negative.
function @may_wrap(%a : u8, %n : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %sum = binary add u8 %a, 200
    %big = cmp uge u8 %sum, 200
    %b = convert trunc i32 i64 %big
    %rest = binary mod i32 %n, 10
    %few = cmp lt i32 %rest, 10
    %less = cmp ge i32 %rest, 0
    %f = convert trunc i32 i64 %few
    %l = convert trunc i32 i64 %less
    %two = binary shl i32 %f, 1
    %four = binary shl i32 %l, 2
    %r0 = binary or i32 %b, %two
    %r = binary or i32 %r0, %four
    return i32 %r
}

global @palette : obj<32x1> [binding=internal] = {
  u8 3
  u8 1
  u8 4
  zero 29
}

function @main() -> i32 {
  block ^entry:
    %d = call u8 @digit(1234567)
    %d_ok = cmp eq u8 %d, 55
    branch %d_ok, ^one, ^bad
  block ^one:
    %e = call u8 @from_the_end(42)
    %e_ok = cmp eq u8 %e, 55
    branch %e_ok, ^two, ^bad
  block ^two:
    %p = call u8 @in_the_palette(255, 6, @palette)
    %p_ok = cmp eq u8 %p, 4
    branch %p_ok, ^three, ^bad
  block ^three:
    %t = call u8 @past_a_test(255)
    %t_ok = cmp eq u8 %t, 55
    branch %t_ok, ^four, ^bad
  block ^four:
    %r = call i64 @a_round_ago(7)
    %r_ok = cmp eq i64 %r, 203
    branch %r_ok, ^five, ^bad
  block ^five:
    %w = call i32 @may_wrap(100, -7)
    %w_ok = cmp eq i32 %w, 2
    branch %w_ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
