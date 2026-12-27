# The kind of a token is the low byte of a word. The reader of the byte cuts it
# out of the word, and a helper cuts the word to 32 bits first and takes the
# byte of that. Both hold the same byte, so the second test is known.
function @kind(%word : i64, %none : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %byte = convert trunc u8 i64 %word
    %other = cmp ne u8 %byte, 11
    branch %other, ^some, ^end

  block ^some:
    %half = convert trunc u32 i64 %word
    %again = convert trunc u8 u32 %half
    %still = cmp ne u8 %again, 11
    branch %still, ^rest, ^end

  block ^rest:
    %wide = convert zext i64 u32 %half
    %payload = binary ushr i64 %wide, 8
    return i64 %payload

  block ^end:
    return i64 %none
}

# Only the last cut has a reader here: one is enough.
function @low_byte(%word : i64) -> u8 [no_inline=yes] {
  block ^entry:
    %half = convert trunc u32 i64 %word
    %quarter = convert trunc u16 u32 %half
    %byte = convert trunc u8 u16 %quarter
    return u8 %byte
}

# A control: a byte from the middle is another one.
function @two_bytes(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %byte = convert trunc u8 i64 %word
    %one = cmp ne u8 %byte, 11
    %half = convert trunc u32 i64 %word
    %moved = binary ushr u32 %half, 8
    %next = convert trunc u8 u32 %moved
    %two = cmp ne u8 %next, 11
    %both = binary add i64 %one, %two
    return i64 %both
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @kind(66827, 5)
    %wa = cmp ne i64 %a, 5
    %b = call i64 @kind(4295033100, 5)
    %wb = cmp ne i64 %b, 257
    %c = call u8 @low_byte(74565)
    %wc = cmp ne u8 %c, 69
    %d = call i64 @two_bytes(66827)
    %wd = cmp ne i64 %d, 1
    %ab = binary or i64 %wa, %wb
    %abc = binary or i64 %ab, %wc
    %wrong = binary or i64 %abc, %wd
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
