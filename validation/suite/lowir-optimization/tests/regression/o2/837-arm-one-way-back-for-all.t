# The loop moves on to the next element before it looks at this one. So all three
# ways back hand the same address to the start: one move behind them is enough.
target aarch64 1

function @see(%x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %r = binary add i32 %x, 1
    return i32 %r
}
function @pick(%from : ptr, %end : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %any = cmp ne ptr %from, %end
    branch %any, ^loop, ^done

  block ^loop:
    %p = phi ptr [^entry: %from, ^small: %next, ^middle: %next, ^large: %next]
    %next = index i32 %p, 1
    %n = load i32 %p
    %neg = cmp lt i32 %n, 0
    branch %neg, ^done, ^small

  block ^small:
    %s = cmp lt i32 %n, 10
    branch %s, ^loop, ^middle

  block ^middle:
    %x = call i32 @see(%n)
    %m = cmp lt i32 %x, 50
    branch %m, ^loop, ^large

  block ^large:
    %y = call i32 @see(%x)
    %l = cmp lt i32 %y, 90
    branch %l, ^loop, ^done

  block ^done:
    %r = phi i32 [^entry: 0, ^loop: %n, ^large: %y]
    return i32 %r
}
# Each way back hands over something else, and there is nothing to share.
function @steps(%n : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i32 [^entry: %n, ^one: %a, ^two: %b]
    %big = cmp gt i32 %i, 100
    branch %big, ^done, ^one

  block ^one:
    %a = call i32 @see(%i)
    %odd = binary and i32 %a, 1
    %is = cmp ne i32 %odd, 0
    branch %is, ^loop, ^two

  block ^two:
    %t = binary mul i32 %a, 3
    %b = call i32 @see(%t)
    jump ^loop

  block ^done:
    return i32 %i
}
function @main() -> i32 [role=entry] {
  slot $list : obj<16x4>
  block ^entry:
    %p = addr $list
    %p1 = index i32 %p, 1
    %p2 = index i32 %p, 2
    %p3 = index i32 %p, 3
    store i32 4, %p
    store i32 40, %p1
    store i32 80, %p2
    store i32 95, %p3
    %end = index i32 %p, 4
    %a = call i32 @pick(%p, %end)
    %b = call i32 @pick(%end, %end)
    %c = call i32 @steps(3)
    %a1 = cmp eq i32 %a, 97
    %b1 = cmp eq i32 %b, 0
    %c1 = cmp gt i32 %c, 100
    %ab = binary and i1 %a1, %b1
    %all = binary and i1 %ab, %c1
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
