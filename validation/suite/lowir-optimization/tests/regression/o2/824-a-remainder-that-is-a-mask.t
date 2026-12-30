# The unsigned remainder by a power of two is a mask, whatever the number is. So
# it joins with the masks around it, and only the last one is left.
function @place(%hash : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %low = binary umod i64 %hash, 64
    %half = binary umod i64 %low, 32
    %odd = binary and i64 %half, 21
    return i64 %odd
}
# A remainder by another number stays.
function @digit(%n : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %d = binary umod i32 %n, 10
    return i32 %d
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @place(-1)
    %a_ok = cmp eq i64 %a, 21
    %b = call i32 @digit(-1)
    %b_ok = cmp eq i32 %b, 5
    %x = select i32 %a_ok, 0, 1
    %y = select i32 %b_ok, %x, 2
    return i32 %y
}
