# A byte is tested as it is and after it was extended to 32 bits, by a bound in
# one place and by a mask in the other. Both tests are bounds of one number, so
# they are one test of a range.

# The mask keeps the top bit: the byte is below 128, and it is not zero.
function @plain(%text : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %byte = load u8 %text
    %wide = convert zext i32 u8 %byte
    %top = binary and i32 %wide, 128
    %low = cmp eq i32 %top, 0
    branch %low, ^more, ^other

  block ^more:
    %some = cmp ne u8 %byte, 0
    branch %some, ^one, ^other

  block ^one:
    return i32 %wide

  block ^other:
    return i32 -1
}

# The second test extends the byte, which is not done yet where the first one
# is made. The byte is one of 1 to 31, and it is replaced.
function @control(%text : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %byte = load u8 %text
    %some = cmp ne u8 %byte, 0
    branch %some, ^more, ^other

  block ^more:
    %wide = convert zext i32 u8 %byte
    %top = binary and i32 %wide, 224
    %low = cmp eq i32 %top, 0
    branch %low, ^one, ^other

  block ^one:
    store u8 32, %text
    return i32 7

  block ^other:
    return i32 9
}

# Either test leads to the same place: from 1 to 127, neither holds.
function @end_or_high(%text : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %byte = load u8 %text
    %end = cmp eq u8 %byte, 0
    branch %end, ^one, ^more

  block ^more:
    %wide = convert zext i32 u8 %byte
    %high = cmp ugt i32 %wide, 127
    branch %high, ^one, ^other

  block ^one:
    return i32 3

  block ^other:
    return i32 5
}

# The bits of this mask are not the top ones: no range.
function @holes(%text : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %byte = load u8 %text
    %wide = convert zext i32 u8 %byte
    %middle = binary and i32 %wide, 96
    %low = cmp eq i32 %middle, 0
    branch %low, ^more, ^other

  block ^more:
    %some = cmp ne u8 %byte, 0
    branch %some, ^one, ^other

  block ^one:
    return i32 11

  block ^other:
    return i32 13
}

# All the bytes.
function @main() -> i32 [role=entry] {
  slot $text : obj<1x1>

  block ^entry:
    %text = addr $text
    jump ^round

  block ^round:
    %at = phi i32 [^entry: 0, ^round: %up]
    %sum = phi i32 [^entry: 1, ^round: %all]
    %byte = convert trunc u8 i32 %at
    store u8 %byte, %text
    %a = call i32 @plain(%text)
    %b = call i32 @control(%text)
    %left = load u8 %text
    %kept = convert zext i32 u8 %left
    store u8 %byte, %text
    %c = call i32 @end_or_high(%text)
    %d = call i32 @holes(%text)
    %ab = binary xor i32 %a, %b
    %cd = binary mul i32 %c, %d
    %cde = binary xor i32 %cd, %kept
    %abcd = binary add i32 %ab, %cde
    %times = binary mul i32 %sum, 31
    %all = binary add i32 %times, %abcd
    %up = binary add i32 %at, 1
    %again = cmp ne i32 %up, 256
    branch %again, ^round, ^done

  block ^done:
    %high = binary ushr i32 %all, 17
    %both = binary xor i32 %all, %high
    %low = binary and i32 %both, 127
    return i32 %low
}
