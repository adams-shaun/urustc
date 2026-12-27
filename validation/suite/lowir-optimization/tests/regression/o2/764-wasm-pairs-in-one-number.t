# A slice is one number of 64 bits here: its address and its length or end.
# Where the program only packs and takes apart such numbers, their halves can
# be values of their own.
target wasm32 1

# The rest of the bytes is a pair in the phi. Each pass takes it apart and
# packs it again.
function @sum(%bytes : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %start = convert trunc u32 i64 %bytes
    %up = binary ushr i64 %bytes, 32
    %size = convert trunc u32 i64 %up
    %first = copy ptr %start
    %last = index u8 %first, %size
    %a0 = copy u32 %first
    %a = convert zext i64 u32 %a0
    %b0 = copy u32 %last
    %b1 = convert zext i64 u32 %b0
    %b = binary shl i64 %b1, 32
    %both = binary or i64 %a, %b
    jump ^head
  block ^head:
    %rest = phi i64 [^entry: %both, ^more: %packed]
    %total = phi i32 [^entry: 0, ^more: %added]
    %at0 = convert trunc u32 i64 %rest
    %at = copy ptr %at0
    %end1 = binary ushr i64 %rest, 32
    %end0 = convert trunc u32 i64 %end1
    %end = copy ptr %end0
    %empty = cmp eq ptr %at, %end
    branch %empty, ^done, ^more
  block ^more:
    %byte = load u8 %at
    %n = convert zext i32 u8 %byte
    %added = binary add i32 %total, %n
    %next = index u8 %at, 1
    %n0 = copy u32 %next
    %n1 = convert zext i64 u32 %n0
    %e0 = copy u32 %end
    %e1 = convert zext i64 u32 %e0
    %e2 = binary shl i64 %e1, 32
    %packed = binary or i64 %n1, %e2
    jump ^head
  block ^done:
    return i32 %total
}

# A load of both halves waits for the two stores.
function @longer(%place : ptr, %other : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %pair = load i64 %place
    %up = binary ushr i64 %pair, 32
    %size = convert trunc u32 i64 %up
    %start = convert trunc u32 i64 %pair
    %from = copy ptr %start
    %first = load u8 %from
    %n = convert zext i32 u8 %first
    %more = binary add i32 %size, %n
    return i32 %more
}

# The product needs the whole number, and so does the call.
function @product(%place : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %number = load i64 %place
    %square = binary mul i64 %number, %number
    %low = convert trunc u32 i64 %number
    %seen = call i32 @seen(%number, %low)
    %wide = convert zext i64 i32 %seen
    %all = binary add i64 %square, %wide
    return i64 %all
}

# A floating-point number has all 64 bits of the pair.
function @bits(%place : ptr, %low : u32, %high : u32) -> f64 [no_inline=yes] {
  block ^entry:
    %l = convert zext i64 u32 %low
    %h0 = convert zext i64 u32 %high
    %h = binary shl i64 %h0, 32
    %new = binary or i64 %l, %h
    %same = cmp eq u32 %low, %high
    branch %same, ^old, ^join
  block ^old:
    %l2 = convert zext i64 u32 %high
    %other = binary or i64 %l2, %h
    jump ^join
  block ^join:
    %pair = phi i64 [^entry: %new, ^old: %other]
    %up = binary ushr i64 %pair, 32
    %size = convert trunc u32 i64 %up
    %start = convert trunc u32 i64 %pair
    store u32 %size, %place
    %after = index u8 %place, 4
    store u32 %start, %after
    %number = copy f64 %pair
    return f64 %number
}

declare function @seen(%number : i64, %low : u32) -> i32 [unwind=no]
