# `low` reads neither %unread nor the word at %place. Three functions compute
# the two and hand them on.
global @sum : i64 = 0

function @low(%n : i64, %unread : i64, %place : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %old = load i64 @sum
    %new = binary add i64 %old, %n
    store i64 %new, @sum
    return i64 %new
}

function @middle(%n : i64, %a : i64, %b : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $kept : i64
  block ^entry:
    %product = binary mul i64 %a, %b
    store i64 %product, $kept
    %place = addr $kept
    %r = call i64 @low(%n, %product, %place)
    %twice = binary shl i64 %r, 1
    return i64 %twice
}

function @high(%n : i64, %a : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %b = binary xor i64 %a, 85
    %r = call i64 @middle(%n, %a, %b)
    %less = binary sub i64 %r, %n
    return i64 %less
}

function @top(%n : i64, %a : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %square = binary mul i64 %a, %a
    %q = call i64 @high(%n, %square)
    %r = call i64 @high(%q, %a)
    return i64 %r
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %first = call i64 @top(5, 9)
    %second = call i64 @top(7, 11)
    %total = binary add i64 %first, %second
    # 5 -> 15 and 7 -> 61.
    %wrong = cmp ne i64 %total, 76
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
