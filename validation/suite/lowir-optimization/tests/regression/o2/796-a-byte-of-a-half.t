# A pair is passed as one i128. The code takes its halves apart and then needs
# only the low byte of the second one. A half is a word with a register of its
# own, so the byte is cut from the half. Cut from the i128 instead, it needs a
# shift of 128 bits, and a code generator without 128-bit registers does that
# in memory.
function @tag_of(%pair : i128) -> i64 [no_inline=yes] {
  block ^entry:
    %up = binary ushr i128 %pair, 64
    %second = convert trunc i64 i128 %up
    %tag = convert trunc u8 i64 %second
    %known = cmp ult u8 %tag, 7
    branch %known, ^some, ^other
  block ^some:
    %first = convert trunc i64 i128 %pair
    %wide = convert zext i64 u8 %tag
    %sum = binary add i64 %first, %wide
    return i64 %sum
  block ^other:
    return i64 0
}

# The first half is a word as well.
function @first_byte(%pair : i128, %at : ptr) -> void [no_inline=yes] {
  block ^entry:
    %first = convert trunc i64 i128 %pair
    %b = convert trunc u8 i64 %first
    store u8 %b, %at
    return void
}

# In a word of 64 bits, nothing is gained by the step through 32 bits.
function @one_word(%w : i64, %at : ptr) -> void [no_inline=yes] {
  block ^entry:
    %h = convert trunc u32 i64 %w
    %b = convert trunc u8 u32 %h
    store u8 %b, %at
    return void
}

global @out : obj<8x8> [binding=internal] = {
  i64 0
}

function @main() -> i32 {
  block ^entry:
    %out = addr @out
    %hi = convert zext i128 i64 773
    %up = binary shl i128 %hi, 64
    %pair = binary or i128 %up, 40
    %a = call i64 @tag_of(%pair)
    call void @first_byte(%pair, %out)
    %b = load u8 %out
    call void @one_word(1027, %out)
    %c = load u8 %out
    %bw = convert zext i64 u8 %b
    %cw = convert zext i64 u8 %c
    %s = binary add i64 %a, %bw
    %t = binary add i64 %s, %cw
    %ok = cmp eq i64 %t, 88
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
