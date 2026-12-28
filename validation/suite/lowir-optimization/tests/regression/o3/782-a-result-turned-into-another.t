# A result is one number: the tag in the low half, the value in the upper half.
# @turned makes another such result of it and tests the tag of that one. The new
# tag is zero where the old one is, whatever the upper half holds.
function @turned(%r : i64, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %r
    %up = binary ushr i64 %r, 32
    %value = convert trunc u32 i64 %up
    %good = cmp eq u32 %tag, 0
    %kept = select u32 %good, %value, 0
    %code = select u32 %good, %tag, 1
    %wide = convert zext i64 u32 %kept
    %high = binary shl i64 %wide, 32
    %fine = cmp eq u32 %code, 0
    %next = select i64 %fine, %high, 1
    %tag2 = convert trunc u32 i64 %next
    %ok = cmp eq u32 %tag2, 0
    branch %ok, ^yes, ^no

  block ^yes:
    %up2 = binary ushr i64 %next, 32
    %v = convert trunc i32 i64 %up2
    return i32 %v

  block ^no:
    store i64 2, %p
    return i32 -1
}

# The shift leaves a bit of the value in the low half, so the new tag depends on
# more than the old one.
function @leaves_a_bit(%r : i64, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %r
    %up = binary ushr i64 %r, 32
    %good = cmp eq u32 %tag, 0
    %high = binary shl i64 %up, 31
    %next = select i64 %good, %high, 1
    %tag2 = convert trunc u32 i64 %next
    %ok = cmp eq u32 %tag2, 0
    branch %ok, ^yes, ^no

  block ^yes:
    return i32 3

  block ^no:
    store i64 2, %p
    return i32 -1
}

# Two is true as well, though its lowest bit is zero.
function @any_bit(%r : i64, %n : i64, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %r
    %two = binary and i64 %n, 2
    %next = select u32 %two, %tag, 1
    %ok = cmp eq u32 %next, 0
    branch %ok, ^yes, ^no

  block ^yes:
    return i32 4

  block ^no:
    store i64 2, %p
    return i32 -1
}

function @main() -> i32 {
  slot $a : i64

  block ^entry:
    %a = addr $a
    store i64 0, $a
    %t1 = call i32 @turned(38654705664, %a)
    %t2 = call i32 @turned(38654705665, %a)
    %b1 = call i32 @leaves_a_bit(4294967296, %a)
    %b2 = call i32 @leaves_a_bit(8589934592, %a)
    %c1 = call i32 @any_bit(0, 2, %a)
    %c2 = call i32 @any_bit(0, 1, %a)
    %t = binary add i32 %t1, %t2
    %b10 = binary mul i32 %b1, 10
    %b = binary add i32 %b10, %b2
    %c5 = binary mul i32 %c1, 5
    %c = binary add i32 %c5, %c2
    %tb = binary add i32 %t, %b
    %all = binary add i32 %tb, %c
    return i32 %all
}
