# Eight bytes are put together into a word, and the first is read again from
# the whole word. The seven others are above it, so the read goes back through
# all the steps, to the argument itself.
function @first_of_eight(%a : u8, %b : u8, %c : u8, %d : u8, %out : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a8 = convert zext i64 u8 %a
    %b8 = convert zext i64 u8 %b
    %c8 = convert zext i64 u8 %c
    %d8 = convert zext i64 u8 %d
    %b1 = binary shl i64 %b8, 8
    %s1 = binary or i64 %a8, %b1
    %c2 = binary shl i64 %c8, 16
    %s2 = binary or i64 %s1, %c2
    %d3 = binary shl i64 %d8, 24
    %s3 = binary or i64 %s2, %d3
    %b4 = binary shl i64 %b8, 32
    %s4 = binary or i64 %s3, %b4
    %c5 = binary shl i64 %c8, 40
    %s5 = binary or i64 %s4, %c5
    %d6 = binary shl i64 %d8, 48
    %s6 = binary or i64 %s5, %d6
    %b7 = binary shl i64 %b8, 56
    %s7 = binary or i64 %s6, %b7
    store i64 %s7, %out
    %first = convert trunc u8 i64 %s7
    %r = convert zext i64 u8 %first
    return i64 %r
}

function @main() -> i64 [binding=strong] {
  slot $out : i64
  block ^entry:
    %p = addr $out
    %r = call i64 @first_of_eight(17, 34, 51, 68, %p)
    %w = load i64 %p
    %good = cmp eq i64 %r, 17
    %top = cmp eq i64 %w, 2469154717971980817
    %both = binary and i64 %good, %top
    %bad = cmp eq i64 %both, 0
    return i64 %bad
}
