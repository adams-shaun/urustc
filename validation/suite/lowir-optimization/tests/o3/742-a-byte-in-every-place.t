# An array of eight equal bytes, read as one number. Each byte was stored on
# its own, so each has an `and` that makes room and an `or` that fills it. The
# result is the byte times 0x0101010101010101.
function @eight(%b : u8) -> i64 [no_inline=yes] {
  slot $bytes : obj<8x8>
  block ^entry:
    %p0 = addr $bytes
    store u8 %b, %p0
    %p1 = index i8 %p0, 1
    store u8 %b, %p1
    %p2 = index i8 %p0, 2
    store u8 %b, %p2
    %p3 = index i8 %p0, 3
    store u8 %b, %p3
    %p4 = index i8 %p0, 4
    store u8 %b, %p4
    %p5 = index i8 %p0, 5
    store u8 %b, %p5
    %p6 = index i8 %p0, 6
    store u8 %b, %p6
    %p7 = index i8 %p0, 7
    store u8 %b, %p7
    %word = load i64 %p0
    return i64 %word
}

# What was in the word before does not matter: every byte of it is replaced.
function @over(%old : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %b = binary ushr i64 %n, 56
    %b1 = binary shl i64 %b, 8
    %b2 = binary shl i64 %b, 16
    %b3 = binary shl i64 %b, 24
    %b4 = binary shl i64 %b, 32
    %b5 = binary shl i64 %b, 40
    %b6 = binary shl i64 %b, 48
    %b7 = binary shl i64 %b, 56
    %m0 = binary and i64 %old, -256
    %w0 = binary or i64 %b, %m0
    %m1 = binary and i64 %w0, -65281
    %w1 = binary or i64 %m1, %b1
    %m2 = binary and i64 %w1, -16711681
    %w2 = binary or i64 %m2, %b2
    %m3 = binary and i64 %w2, -4278190081
    %w3 = binary or i64 %m3, %b3
    %m4 = binary and i64 %w3, -1095216660481
    %w4 = binary or i64 %m4, %b4
    %m5 = binary and i64 %w4, -280375465082881
    %w5 = binary or i64 %m5, %b5
    %m6 = binary and i64 %w5, -71776119061217281
    %w6 = binary or i64 %m6, %b6
    %m7 = binary and i64 %w6, 72057594037927935
    %w7 = binary or i64 %m7, %b7
    return i64 %w7
}

function @four(%n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %b = binary and u32 %n, 255
    %b1 = binary shl u32 %b, 8
    %b2 = binary shl u32 %b, 16
    %b3 = binary shl u32 %b, 24
    %w1 = binary or u32 %b, %b1
    %w2 = binary or u32 %w1, %b2
    %w3 = binary or u32 %w2, %b3
    return u32 %w3
}

# A control: this value may be larger than a byte, and then its upper bits run
# into the next place. 0x101 gives 0x01010101 here and 0x02020201 as a product.
function @more_than_a_byte(%n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %b1 = binary shl u32 %n, 8
    %b2 = binary shl u32 %n, 16
    %b3 = binary shl u32 %n, 24
    %w1 = binary or u32 %n, %b1
    %w2 = binary or u32 %w1, %b2
    %w3 = binary or u32 %w2, %b3
    return u32 %w3
}

# A control: the third place keeps its old byte.
function @one_place_kept(%old : u32, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %b = binary and u32 %n, 255
    %b1 = binary shl u32 %b, 8
    %b3 = binary shl u32 %b, 24
    %m = binary and u32 %old, 16711680
    %w1 = binary or u32 %b, %b1
    %w2 = binary or u32 %w1, %m
    %w3 = binary or u32 %w2, %b3
    return u32 %w3
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %eight = call i64 @eight(165)
    %a = cmp ne i64 %eight, -6510615555426900571
    %over = call i64 @over(-81985529216486896, 2449958197289549824)
    %b = cmp ne i64 %over, 2459565876494606882
    %four = call u32 @four(4660)
    %c = cmp ne u32 %four, 875836468
    %more = call u32 @more_than_a_byte(257)
    %d = cmp ne u32 %more, 16843009
    %kept = call u32 @one_place_kept(287454020, 18)
    %e = cmp ne u32 %kept, 304222738
    %ab = binary or i64 %a, %b
    %abc = binary or i64 %ab, %c
    %abcd = binary or i64 %abc, %d
    %wrong = binary or i64 %abcd, %e
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
