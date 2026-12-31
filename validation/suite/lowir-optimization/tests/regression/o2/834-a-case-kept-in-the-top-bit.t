# A number of elements is at most 2^63 - 1, and 2^63 says that there is no list.
# Under the mask, only 2^63 has the top bit: a test of the sign needs no constant.
function @no_list(%word : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %n = binary ushr i64 %word, 1
    %top = binary and i64 %word, 1
    %up = binary shl i64 %top, 63
    %none = cmp ne i64 %top, 0
    %room = select i64 %none, -9223372036854775808, %n
    %is = cmp eq i64 %room, -9223372036854775808
    %r = select i32 %is, 7, 9
    %other = convert trunc i32 i64 %up
    %s = binary add i32 %r, %other
    return i32 %s
}
# Nothing bounds this number. 2^63 + 1 is not 2^63, but its sign is the same.
function @any_number(%n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %is = cmp eq i64 %n, -9223372036854775808
    %r = select i32 %is, 7, 9
    return i32 %r
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i32 @no_list(1)
    %b = call i32 @no_list(-2)
    %c = call i32 @any_number(-9223372036854775808)
    %d = call i32 @any_number(-9223372036854775807)
    %a1 = cmp eq i32 %a, 7
    %b1 = cmp eq i32 %b, 9
    %c1 = cmp eq i32 %c, 7
    %d1 = cmp eq i32 %d, 9
    %ab = binary and i1 %a1, %b1
    %cd = binary and i1 %c1, %d1
    %all = binary and i1 %ab, %cd
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
