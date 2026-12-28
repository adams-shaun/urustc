# The order of two values is a number, `(a > b) - (a < b)`. By a second key
# where the first ones are equal, it is one of two such numbers. A test of the
# joined number asks each of them, and one comparison answers for each.

# Is `a` below `b` by two keys?
function @below(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a1 = load volatile i64 %a
    %b1 = load volatile i64 %b
    %less1 = cmp ult i64 %a1, %b1
    %more1 = cmp ugt i64 %a1, %b1
    %d1 = binary sub i64 %more1, %less1
    %order1 = convert trunc i8 i64 %d1
    %same = cmp eq i64 %a1, %b1
    branch %same, ^second, ^done
  block ^second:
    %a_at = index i8 %a, 8
    %b_at = index i8 %b, 8
    %a2 = load volatile i32 %a_at
    %b2 = load volatile i32 %b_at
    %less2 = cmp lt i32 %a2, %b2
    %more2 = cmp gt i32 %a2, %b2
    %d2 = binary sub i64 %more2, %less2
    %order2 = convert trunc i8 i64 %d2
    jump ^done
  block ^done:
    %order = phi i8 [^entry: %order1, ^second: %order2]
    %below = cmp eq i8 %order, -1
    return i64 %below
}

# Not above, in a type that also has a number for "no order": 2. No input is 2,
# so nothing goes to `^none`, and then only one test reads the number.
function @not_above(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a1 = load volatile i64 %a
    %b1 = load volatile i64 %b
    %less1 = cmp ult i64 %a1, %b1
    %more1 = cmp ugt i64 %a1, %b1
    %d1 = binary sub i64 %more1, %less1
    %order1 = convert trunc i8 i64 %d1
    %same = cmp eq i64 %a1, %b1
    branch %same, ^second, ^joined
  block ^second:
    %a_at = index i8 %a, 8
    %b_at = index i8 %b, 8
    %a2 = load volatile i32 %a_at
    %b2 = load volatile i32 %b_at
    %less2 = cmp lt i32 %a2, %b2
    %more2 = cmp gt i32 %a2, %b2
    %d2 = binary sub i64 %more2, %less2
    %order2 = convert trunc i8 i64 %d2
    jump ^joined
  block ^joined:
    %order = phi i8 [^entry: %order1, ^second: %order2]
    %none = cmp eq i8 %order, 2
    branch %none, ^none, ^some
  block ^some:
    %le = cmp le i8 %order, 0
    jump ^done
  block ^none:
    jump ^done
  block ^done:
    %result = phi i64 [^some: %le, ^none: 0]
    return i64 %result
}

# One input is a constant, one is a truth in 8 bits, and one is a choice of two
# constants.
function @mixed(%way : i32, %x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %way, ^last, 0:^first, 1:^second
  block ^first:
    call void @seen(1)
    jump ^done
  block ^second:
    call void @seen(2)
    %equal = cmp eq i64 %x, %y
    %small = convert trunc i8 i64 %equal
    jump ^done
  block ^last:
    call void @seen(3)
    %over = cmp gt i64 %x, %y
    %one_of = select i8 %over, 5, 1
    jump ^done
  block ^done:
    %tag = phi i8 [^first: 5, ^second: %small, ^last: %one_of]
    %is_one = cmp eq i8 %tag, 1
    return i64 %is_one
}

# The number itself is asked for, so it has to be made.
function @kept(%a : ptr, %b : ptr, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a1 = load volatile i64 %a
    %b1 = load volatile i64 %b
    %less1 = cmp ult i64 %a1, %b1
    %more1 = cmp ugt i64 %a1, %b1
    %d1 = binary sub i64 %more1, %less1
    %order1 = convert trunc i8 i64 %d1
    %same = cmp eq i64 %a1, %b1
    branch %same, ^second, ^done
  block ^second:
    %a_at = index i8 %a, 8
    %b_at = index i8 %b, 8
    %a2 = load volatile i32 %a_at
    %b2 = load volatile i32 %b_at
    %less2 = cmp lt i32 %a2, %b2
    %more2 = cmp gt i32 %a2, %b2
    %d2 = binary sub i64 %more2, %less2
    %order2 = convert trunc i8 i64 %d2
    jump ^done
  block ^done:
    %order = phi i8 [^entry: %order1, ^second: %order2]
    store volatile i8 %order, %to
    %below = cmp eq i8 %order, -1
    return i64 %below
}

# Nobody knows what the loaded number is.
function @unknown(%a : ptr, %x : i64, %y : i64, %way : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %less1 = cmp lt i64 %x, %y
    %more1 = cmp gt i64 %x, %y
    %d1 = binary sub i64 %more1, %less1
    %order1 = convert trunc i8 i64 %d1
    branch %way, ^second, ^done
  block ^second:
    call void @seen(4)
    %order2 = load volatile i8 %a
    jump ^done
  block ^done:
    %order = phi i8 [^entry: %order1, ^second: %order2]
    %below = cmp eq i8 %order, -1
    return i64 %below
}

global @count : i64 [binding=internal] = 0
function @seen(%n : i64) -> void [no_inline=yes] {
  block ^entry:
    %old = load volatile i64 @count
    %new = binary add i64 %old, %n
    store volatile i64 %new, @count
    return void
}

global @rows : obj<80x8> [binding=internal] = {
  i64 5
  i32 -7
  i32 0
  i64 5
  i32 3
  i32 0
  i64 -1
  i32 -9
  i32 0
  i64 0
  i32 9
  i32 0
  i64 5
  i32 3
  i32 0
}
global @to : i64 [binding=internal] = 0

# Every pair of rows, one bit for each answer.
function @main() -> i32 {
  block ^entry:
    %rows = addr @rows
    %to = addr @to
    jump ^outer
  block ^outer:
    %i = phi i64 [^entry: 0, ^next: %i1]
    %sum0 = phi i64 [^entry: 0, ^next: %sum9]
    %at_i = binary mul i64 %i, 16
    %a = index i8 %rows, %at_i
    jump ^inner
  block ^inner:
    %j = phi i64 [^outer: 0, ^inner: %j1]
    %sum1 = phi i64 [^outer: %sum0, ^inner: %sum9]
    %at_j = binary mul i64 %j, 16
    %b = index i8 %rows, %at_j
    %r1 = call i64 @below(%a, %b)
    %r2 = call i64 @not_above(%a, %b)
    %r3 = call i64 @kept(%a, %b, %to)
    %made = load volatile i8 %to
    %wide = convert sext i64 i8 %made
    %sum2 = binary mul i64 %sum1, 7
    %sum3 = binary add i64 %sum2, %r1
    %sum4 = binary mul i64 %sum3, 3
    %sum5 = binary add i64 %sum4, %r2
    %sum6 = binary mul i64 %sum5, 3
    %sum7 = binary add i64 %sum6, %r3
    %sum8 = binary mul i64 %sum7, 5
    %sum9 = binary add i64 %sum8, %wide
    %j1 = binary add i64 %j, 1
    %more_j = cmp ult i64 %j1, 5
    branch %more_j, ^inner, ^next
  block ^next:
    %i1 = binary add i64 %i, 1
    %more_i = cmp ult i64 %i1, 5
    branch %more_i, ^outer, ^rest
  block ^rest:
    store volatile i64 255, %to
    %m0 = call i64 @mixed(0, 1, 1)
    %m1 = call i64 @mixed(1, 4, 4)
    %m2 = call i64 @mixed(1, 4, 5)
    %m3 = call i64 @mixed(2, 4, 5)
    %m4 = call i64 @mixed(2, 5, 4)
    %u0 = call i64 @unknown(%to, 1, 2, 0)
    %u1 = call i64 @unknown(%to, 2, 1, 0)
    %u2 = call i64 @unknown(%to, 2, 1, 1)
    %n1 = binary shl i64 %m1, 1
    %n2 = binary shl i64 %m2, 2
    %n3 = binary shl i64 %m3, 3
    %n4 = binary shl i64 %m4, 4
    %n5 = binary shl i64 %u0, 5
    %n6 = binary shl i64 %u1, 6
    %n7 = binary shl i64 %u2, 7
    %o1 = binary or i64 %m0, %n1
    %o2 = binary or i64 %n2, %n3
    %o3 = binary or i64 %n4, %n5
    %o4 = binary or i64 %n6, %n7
    %o5 = binary or i64 %o1, %o2
    %o6 = binary or i64 %o3, %o4
    %o7 = binary or i64 %o5, %o6
    %good1 = cmp eq i64 %o7, 170
    %good2 = cmp eq i64 %sum9, -4395546330315016752
    %good = binary and i64 %good1, %good2
    %bad = binary xor i64 %good, 1
    %status = convert trunc i32 i64 %bad
    return i32 %status
}
