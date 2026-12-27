# A name is looked up in a table and compared with a text. The table is copied
# to a slot first, so that the length of the name is a constant is found by the
# last passes over the function. They follow the same level as the others: the
# comparison of eight bytes is one of two numbers, without the bits in which
# these differ.
declare function @memcmp(%a : ptr, %b : ptr, %n : i64) -> i32 [linkage=c]
global @kind : obj<1x1> [storage=readonly] = {
  u8 1
}

global @one : obj<8x8> [storage=readonly] = {
  i64 1
}

global @names : obj<32x8> [storage=readonly] = {
  ptr addr @one
  i64 1
  ptr addr @one
  i64 8
}

function @same(%a : ptr, %b : ptr, %n : i64) -> i64 [inline_hint=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, %n)
    %is = cmp eq i32 %order, 0
    return i64 %is
}

function @name(%which : u8) -> i128 {
  slot $names : obj<32x8>
  block ^entry:
    %wide = convert zext i64 u8 %which
    %names = addr @names
    copyobj 32x8 %names, $names
    %by = binary mul i64 %wide, 16
    %own = addr $names
    %at = index i8 %own, %by
    %pair = load i128 %at
    return i128 %pair
}

function @is_second(%other : ptr, %length : i64) -> i64 [no_inline=yes] {
  slot $kind : obj<1x1>
  block ^entry:
    %kinds = addr @kind
    copyobj 1x1 %kinds, $kind
    %which = load u8 $kind
    %pair = call i128 @name(%which)
    %high = binary ushr i128 %pair, 64
    %n = convert trunc i64 i128 %high
    %same = cmp eq i64 %n, %length
    branch %same, ^look, ^no

  block ^look:
    %low = convert trunc i64 i128 %pair
    %text = copy ptr %low
    %is = call i64 @same(%text, %other, %n)
    return i64 %is

  block ^no:
    return i64 0
}

function @main() -> i32 [role=entry] {
  slot $word : i64
  block ^entry:
    %word = addr $word
    store i64 1, %word
    %a = call i64 @is_second(%word, 8)
    %b = call i64 @is_second(%word, 1)
    store i64 257, %word
    %c = call i64 @is_second(%word, 8)
    %bc = binary or i64 %b, %c
    %not = binary xor i64 %a, 1
    %wrong = binary or i64 %bc, %not
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
