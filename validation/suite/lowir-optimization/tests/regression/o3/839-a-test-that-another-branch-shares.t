# At %n == 8 the test of ^short is decided, so the way from ^eight can go on to
# ^rest. But ^rest branches on the same result, which this way no longer computes.
# With a comparison of its own in ^rest, nothing stands in the way.
global @seen : i64 [binding=internal] = 0
function @note(%v : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %g = addr @seen
    %old = load i64 %g
    %m = binary mul i64 %old, 7
    %new = binary add i64 %m, %v
    store i64 %new, %g
    %r = cmp gt i64 %v, 20
    return i32 %r
}
function @f(%n : i64, %v : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %is8 = cmp eq i64 %n, 8
    branch %is8, ^eight, ^short
  block ^eight:
    %a = call i32 @note(%v)
    branch %a, ^hit, ^short
  block ^short:
    %is4 = cmp eq i64 %n, 4
    branch %is4, ^four, ^rest
  block ^four:
    %w = binary add i64 %v, 1
    %b = call i32 @note(%w)
    branch %b, ^hit, ^rest
  block ^rest:
    %x = binary add i64 %v, 2
    %c = call i32 @note(%x)
    branch %is4, ^last, ^none
  block ^last:
    %y = binary add i64 %v, 3
    %d = call i32 @note(%y)
    %dw = convert sext i64 i32 %d
    return i64 %dw
  block ^hit:
    return i64 100
  block ^none:
    return i64 200
}
function @main() -> i32 {
  block ^entry:
    %a = call i64 @f(8, 1)
    %b = call i64 @f(8, 30)
    %c = call i64 @f(4, 1)
    %d = call i64 @f(4, 18)
    %e = call i64 @f(4, 20)
    %f = call i64 @f(5, 1)
    %c0 = cmp eq i64 %a, 200
    %c1 = cmp eq i64 %b, 100
    %c2 = cmp eq i64 %c, 0
    %c3 = cmp eq i64 %d, 1
    %c4 = cmp eq i64 %e, 100
    %c5 = cmp eq i64 %f, 200
    %x0 = binary and i32 %c0, %c1
    %x1 = binary and i32 %c2, %c3
    %x2 = binary and i32 %c4, %c5
    %y0 = binary and i32 %x0, %x1
    %y1 = binary and i32 %y0, %x2
    %r = binary xor i32 %y1, 1
    return i32 %r
}
