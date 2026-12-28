# The marks of a group of 16 places travel in the low half of an i32, as in an
# iterator whose record was packed into one word. The upper half came with the
# record and nothing reads it. The word goes round two loops: one takes the
# next mark, the other looks for the next group that has any.
function @sum_marked(%groups : ptr, %marks0 : u16, %rest0 : u16, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %low0 = convert zext i32 u16 %marks0
    %wide0 = convert zext i32 u16 %rest0
    %high0 = binary shl i32 %wide0, 16
    %first = binary or i32 %high0, %low0
    %none = cmp eq i64 %count, 0
    branch %none, ^done, ^next

  block ^next:
    %left = phi i64 [^entry: %count, ^take: %fewer]
    %sum = phi i64 [^entry: 0, ^take: %more]
    %at = phi ptr [^entry: %groups, ^take: %here]
    %word = phi i32 [^entry: %first, ^take: %rest]
    %marks = convert trunc u16 i32 %word
    %empty = cmp eq u16 %marks, 0
    branch %empty, ^search, ^take

  block ^search:
    %from = phi ptr [^next: %at, ^search: %to]
    %old = phi i32 [^next: %word, ^search: %new]
    %to = index i8 %from, 2
    %group = load u16 %to
    %upper = binary and i32 %old, -65536
    %wide = convert zext i32 u16 %group
    %new = binary or i32 %upper, %wide
    %still = cmp eq u16 %group, 0
    branch %still, ^search, ^take

  block ^take:
    %here = phi ptr [^next: %at, ^search: %to]
    %full = phi i32 [^next: %word, ^search: %new]
    %set = convert trunc u16 i32 %full
    %set32 = convert zext u32 u16 %set
    %place = unary ctz u32 %set32
    %less = binary sub u16 %set, 1
    %without = binary and u16 %less, %set
    %kept = binary and i32 %full, -65536
    %part = convert zext i32 u16 %without
    %rest = binary or i32 %kept, %part
    %p64 = convert zext i64 u32 %place
    %more = binary add i64 %sum, %p64
    %fewer = binary sub i64 %left, 1
    %end = cmp eq i64 %fewer, 0
    branch %end, ^done, ^next

  block ^done:
    %result = phi i64 [^entry: 0, ^take: %more]
    return i64 %result
}

# Here the word itself is stored, with its upper half.
function @last_word(%groups : ptr, %marks0 : u16, %rest0 : u16, %count : i64, %out : ptr) -> void [no_inline=yes] {
  block ^entry:
    %low0 = convert zext i32 u16 %marks0
    %wide0 = convert zext i32 u16 %rest0
    %high0 = binary shl i32 %wide0, 16
    %start = binary or i32 %high0, %low0
    jump ^next

  block ^next:
    %left = phi i64 [^entry: %count, ^next: %fewer]
    %at = phi ptr [^entry: %groups, ^next: %to]
    %word = phi i32 [^entry: %start, ^next: %new]
    %marks = convert trunc u16 i32 %word
    %group = load u16 %at
    %both = binary xor u16 %group, %marks
    %upper = binary and i32 %word, -65536
    %wide = convert zext i32 u16 %both
    %new = binary or i32 %upper, %wide
    %to = index i8 %at, 2
    %fewer = binary sub i64 %left, 1
    %end = cmp eq i64 %fewer, 0
    branch %end, ^done, ^next

  block ^done:
    store i32 %new, %out
    return void
}

global @groups : obj<8x8> = {
  i64 -9223370799904194551
}

function @main() -> i64 [binding=strong] {
  slot $out : i32
  block ^entry:
    %p = addr @groups
    %o = addr $out
    %a = call i64 @sum_marked(%p, 6, 4660, 5)
    call void @last_word(%p, 1, 4661, 4, %o)
    %w = load i32 %o
    %a1 = cmp eq i64 %a, 31
    %w1 = cmp eq i32 %w, 305496360
    %both = binary and i64 %a1, %w1
    %bad = cmp eq i64 %both, 0
    return i64 %bad
}
