# @even and @odd call each other and only read memory, which is known once both
# were optimized. So the load behind the call in @known becomes a constant late,
# and the test of it folds after that. @poke may write what the load reads.
function @even(%q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %done = cmp eq i64 %n, 0
    branch %done, ^last, ^more

  block ^last:
    %v = load i64 %q
    return i64 %v

  block ^more:
    %m = binary sub i64 %n, 1
    %r = call i64 @odd(%q, %m)
    %t = binary mul i64 %r, 3
    return i64 %t
}

function @odd(%q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %done = cmp eq i64 %n, 0
    branch %done, ^last, ^more

  block ^last:
    return i64 7

  block ^more:
    %m = binary sub i64 %n, 1
    %r = call i64 @even(%q, %m)
    %t = binary add i64 %r, 1
    return i64 %t
}

function @known(%p : ptr, %q : ptr, %n : i64) -> i64 {
  block ^entry:
    store i64 5, %p
    %r = call i64 @even(%q, %n)
    %v = load i64 %p
    %five = cmp eq i64 %v, 5
    branch %five, ^same, ^other

  block ^same:
    %w = binary shl i64 %v, 4
    %s = binary add i64 %r, %w
    return i64 %s

  block ^other:
    %t = call i64 @odd(%p, %n)
    return i64 %t
}

function @poke(%q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    store i64 %n, %q
    return i64 %n
}

function @changed(%p : ptr, %q : ptr, %n : i64) -> i64 {
  block ^entry:
    store i64 5, %p
    %r = call i64 @poke(%q, %n)
    %v = load i64 %p
    %five = cmp eq i64 %v, 5
    branch %five, ^same, ^other

  block ^same:
    %w = binary shl i64 %v, 4
    %s = binary add i64 %r, %w
    return i64 %s

  block ^other:
    %t = call i64 @odd(%p, %n)
    return i64 %t
}

function @main() -> i32 {
  slot $a : i64
  slot $b : i64

  block ^entry:
    store i64 2, $b
    %a = addr $a
    %b = addr $b
    %x = call i64 @known(%a, %b, 3)
    %y = call i64 @changed(%a, %b, 4)
    %z = call i64 @changed(%a, %a, 1)
    %xy = binary add i64 %x, %y
    %xyz = binary add i64 %xy, %z
    %r = convert trunc i32 i64 %xyz
    return i32 %r
}
