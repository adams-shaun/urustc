# Two records of two numbers are compared by the first number, and by the second
# if the first ones are equal. Eight bytes behind each argument are readable,
# and nothing writes them while the function runs. So the second numbers can be
# read before it is known whether they count, and no branch is left.
function @less(%a : ptr [alias=readonly, object_bytes=8], %b : ptr [alias=readonly, object_bytes=8]) -> i1 [no_inline=yes] {
  block ^entry:
    %a0 = load u32 %a
    %b0 = load u32 %b
    %same = cmp eq u32 %a0, %b0
    branch %same, ^second, ^first
  block ^first:
    %c0 = cmp ult u32 %a0, %b0
    %r0 = convert trunc u8 i64 %c0
    %t0 = convert trunc i1 u8 %r0
    jump ^done
  block ^second:
    %a_at = index inbounds i8 %a, 4
    %b_at = index inbounds i8 %b, 4
    %a1 = load u32 %a_at
    %b1 = load u32 %b_at
    %c1 = cmp ult u32 %a1, %b1
    %t1 = convert trunc i1 i64 %c1
    jump ^done
  block ^done:
    %r = phi i1 [^first: %t0, ^second: %t1]
    return i1 %r
}

# The same, but nothing says that the bytes stay as they are.
function @open(%a : ptr [object_bytes=8], %b : ptr [object_bytes=8]) -> i1 [no_inline=yes] {
  block ^entry:
    %a0 = load u32 %a
    %b0 = load u32 %b
    %same = cmp eq u32 %a0, %b0
    branch %same, ^second, ^first
  block ^first:
    %c0 = cmp ult u32 %a0, %b0
    %r0 = convert trunc u8 i64 %c0
    %t0 = convert trunc i1 u8 %r0
    jump ^done
  block ^second:
    %a_at = index inbounds i8 %a, 4
    %b_at = index inbounds i8 %b, 4
    %a1 = load u32 %a_at
    %b1 = load u32 %b_at
    %c1 = cmp ult u32 %a1, %b1
    %t1 = convert trunc i1 i64 %c1
    jump ^done
  block ^done:
    %r = phi i1 [^first: %t0, ^second: %t1]
    return i1 %r
}

# Here only the first number is known to be readable.
function @short(%a : ptr [alias=readonly, object_bytes=4], %b : ptr [alias=readonly, object_bytes=4]) -> i1 [no_inline=yes] {
  block ^entry:
    %a0 = load u32 %a
    %b0 = load u32 %b
    %same = cmp eq u32 %a0, %b0
    branch %same, ^second, ^first
  block ^first:
    %c0 = cmp ult u32 %a0, %b0
    %r0 = convert trunc u8 i64 %c0
    %t0 = convert trunc i1 u8 %r0
    jump ^done
  block ^second:
    %a_at = index inbounds i8 %a, 4
    %b_at = index inbounds i8 %b, 4
    %a1 = load u32 %a_at
    %b1 = load u32 %b_at
    %c1 = cmp ult u32 %a1, %b1
    %t1 = convert trunc i1 i64 %c1
    jump ^done
  block ^done:
    %r = phi i1 [^first: %t0, ^second: %t1]
    return i1 %r
}

# A tag tells whether the byte behind it is a truth value. If it is not, the byte
# can be any number, and what was read ahead must not reach the result.
function @truth_or_one(%a : ptr [alias=readonly, object_bytes=2]) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = load u8 %a
    %is_truth = cmp eq u8 %tag, 0
    branch %is_truth, ^truth, ^done
  block ^truth:
    %at = index inbounds i8 %a, 1
    %byte = load u8 %at
    %bit = convert trunc i1 u8 %byte
    jump ^done
  block ^done:
    %r = phi i1 [^entry: 1, ^truth: %bit]
    %wide = convert zext i64 i1 %r
    return i64 %wide
}

# After inlining, nobody knows how much is readable behind `%at`. The function
# must have lost its branch before that.
function @less_inside(%a : ptr [alias=readonly, object_bytes=8], %b : ptr [alias=readonly, object_bytes=8]) -> i1 [binding=internal, inline_hint=yes] {
  block ^entry:
    %a0 = load u32 %a
    %b0 = load u32 %b
    %same = cmp eq u32 %a0, %b0
    branch %same, ^second, ^first
  block ^first:
    %c0 = cmp ult u32 %a0, %b0
    %r0 = convert trunc u8 i64 %c0
    %t0 = convert trunc i1 u8 %r0
    jump ^done
  block ^second:
    %a_at = index inbounds i8 %a, 4
    %b_at = index inbounds i8 %b, 4
    %a1 = load u32 %a_at
    %b1 = load u32 %b_at
    %c1 = cmp ult u32 %a1, %b1
    %t1 = convert trunc i1 i64 %c1
    jump ^done
  block ^done:
    %r = phi i1 [^first: %t0, ^second: %t1]
    return i1 %r
}

function @below(%from : ptr, %count : i64, %limit : ptr [alias=readonly, object_bytes=8]) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: 0, ^loop: %more]
    %at = index i64 %from, %i
    %is_less = call i1 @less_inside(%at, %limit)
    %one = convert zext i64 i1 %is_less
    %more = binary add i64 %sum, %one
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, %count
    branch %again, ^loop, ^done
  block ^done:
    return i64 %more
}

# Merging two sorted rows moves one place on by `!less` and the other one by
# `!!less`, which is `less`.
function @step(%left : ptr, %right : ptr, %is_less : i1) -> i64 [no_inline=yes] {
  block ^entry:
    %from_left = unary not i1 %is_less
    %l = convert zext i64 i1 %from_left
    %left2 = index i64 %left, %l
    %from_right = unary not i1 %from_left
    %r = convert zext i64 i1 %from_right
    %right2 = index i64 %right, %r
    %x = load i64 %left2
    %y = load i64 %right2
    %d = binary sub i64 %x, %y
    return i64 %d
}

global @tagged : obj<6x1> [binding=internal] = {
  u8 0
  u8 1
  u8 0
  u8 0
  u8 7
  u8 6
}

global @rows : obj<48x8> [binding=internal] = {
  u32 3
  u32 9
  u32 3
  u32 4
  u32 2
  u32 4294967295
  u32 4294967295
  u32 0
  u32 3
  u32 5
  u32 3
  u32 6
}

function @main() -> i32 {
  block ^entry:
    %rows = addr @rows
    %limit = index i64 %rows, 4
    jump ^pairs
  block ^pairs:
    %i = phi i64 [^entry: 0, ^pairs: %next]
    %h = phi i64 [^entry: 1, ^pairs: %h3]
    %x = binary udiv i64 %i, 6
    %y = binary umod i64 %i, 6
    %a = index i64 %rows, %x
    %b = index i64 %rows, %y
    %r1 = call i1 @less(%a, %b)
    %r2 = call i1 @open(%a, %b)
    %r3 = call i1 @short(%a, %b)
    %n1 = convert zext i64 i1 %r1
    %n2 = convert zext i64 i1 %r2
    %n3 = convert zext i64 i1 %r3
    %m1 = binary mul i64 %h, 3
    %h1 = binary add i64 %m1, %n1
    %m2 = binary mul i64 %h1, 3
    %h2 = binary add i64 %m2, %n2
    %m3 = binary mul i64 %h2, 3
    %h3 = binary add i64 %m3, %n3
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, 36
    branch %again, ^pairs, ^count
  block ^count:
    %n = call i64 @below(%rows, 6, %limit)
    %d1 = call i64 @step(%rows, %rows, 0)
    %d2 = call i64 @step(%rows, %rows, 1)
    %zero = binary add i64 %d1, %d2
    %ok = cmp eq i64 %h3, -5669814589785581200
    branch %ok, ^then, ^bad
  block ^then:
    %ok2 = cmp eq i64 %n, 2
    branch %ok2, ^last, ^bad
  block ^last:
    %tagged = addr @tagged
    %tagged2 = index i8 %tagged, 2
    %tagged3 = index i8 %tagged, 4
    %u1 = call i64 @truth_or_one(%tagged)
    %u2 = call i64 @truth_or_one(%tagged2)
    %u3 = call i64 @truth_or_one(%tagged3)
    %v1 = binary mul i64 %u1, 100
    %v2 = binary mul i64 %u2, 10
    %v3 = binary add i64 %v1, %v2
    %v4 = binary add i64 %v3, %u3
    %off = binary add i64 %v4, %zero
    %ok3 = cmp eq i64 %off, 101
    branch %ok3, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
