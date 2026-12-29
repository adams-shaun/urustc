# The index of an access is a sum with a part that is the same in every round.
# Added to the pointer before the loop, it leaves the counter as the index.
global @from : obj<192x8> = zero
global @to : obj<192x8> = zero

# to[n - i] = from[a + i]. The one that goes down needs a counter of its own.
function @turned(%to : ptr, %from : ptr, %a : i64, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %k = binary add i64 %a, %i
    %p = index i32 %from, %k
    %v = load i32 %p
    %m = binary sub i64 %n, %i
    %q = index i32 %to, %m
    store i32 %v, %q
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^body, ^done
  block ^done:
    return void
}

# The indexes count bytes, and the loop starts late. For a below zero the
# pointer itself lies before the object, and no access does.
function @total(%x : ptr, %a : i64, %b : i64, %start : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^body
  block ^body:
    %i = phi i64 [^entry: %start, ^body: %next]
    %s = phi i64 [^entry: 0, ^body: %sum]
    %k = binary add i64 %a, %i
    %kb = binary mul nowrap i64 %k, 8
    %p = index inbounds u8 %x, %kb
    %v = load i64 %p
    %m = binary sub i64 %b, %i
    %mb = binary mul nowrap i64 %m, 8
    %q = index inbounds u8 %x, %mb
    %w = load i64 %q
    %s3 = binary mul i64 %s, 3
    %sv = binary add i64 %s3, %v
    %sum = binary add i64 %sv, %w
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^body, ^done
  block ^done:
    return i64 %sum
}

# A test reads the sum too. The addition stays, and a second index beside it
# would save nothing.
function @within(%x : ptr, %a : i64, %n : i64, %len : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %next]
    %s = phi i64 [^entry: 0, ^body: %sum]
    %k = binary add i64 %a, %i
    %in = cmp ult i64 %k, %len
    branch %in, ^body, ^out
  block ^body:
    %p = index i32 %x, %k
    %v = load u32 %p
    %w = convert zext i64 u32 %v
    %s5 = binary mul i64 %s, 5
    %sum = binary add i64 %s5, %w
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^head, ^done
  block ^done:
    return i64 %sum
  block ^out:
    %e = binary add i64 %s, 1000
    return i64 %e
}

# Only some rounds get to the access.
function @some(%x : ptr, %a : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^join: %next]
    %s = phi i64 [^entry: 0, ^join: %sum]
    %low = binary and i64 %i, 3
    %z = cmp eq i64 %low, 0
    branch %z, ^read, ^join
  block ^read:
    %k = binary add i64 %a, %i
    %p = index i32 %x, %k
    %v = load u32 %p
    %w = convert zext i64 u32 %v
    %r = binary add i64 %s, %w
    jump ^join
  block ^join:
    %t = phi i64 [^head: %s, ^read: %r]
    %t3 = binary mul i64 %t, 3
    %sum = binary add i64 %t3, 1
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^head, ^done
  block ^done:
    return i64 %sum
}

# from[k] = k * k * 7 + 3 as words, and to[k] = 0.
function @fill() -> void [no_inline=yes] {
  block ^entry:
    %at = addr @from
    %to = addr @to
    zeroinit 192x8 %to
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %n = convert trunc i32 i64 %i
    %n2 = binary mul i32 %n, %n
    %t = binary mul i32 %n2, 7
    %v = binary add i32 %t, 3
    %p = index i32 %at, %i
    store i32 %v, %p
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 48
    branch %c, ^body, ^done
  block ^done:
    return void
}

# 31 * hash + word over the 48 words of @to.
function @hash() -> i64 [no_inline=yes] {
  block ^entry:
    %at = addr @to
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %h = phi i64 [^entry: 7, ^body: %sum]
    %p = index i32 %at, %i
    %v = load u32 %p
    %w = convert zext i64 u32 %v
    %m = binary mul i64 %h, 31
    %sum = binary add i64 %m, %w
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 48
    branch %c, ^body, ^done
  block ^done:
    return i64 %sum
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %from = addr @from
    %to = addr @to
    call void @fill()
    call void @turned(%to, %from, 5, 37)
    %r0 = call i64 @hash()
    %c0 = cmp eq i64 %r0, -2497008027256002981
    branch %c0, ^case1, ^bad0
  block ^bad0:
    return i32 1
  block ^case1:
    call void @fill()
    call void @turned(%to, %from, 0, 1)
    %r1 = call i64 @hash()
    %c1 = cmp eq i64 %r1, -2746799543219541814
    branch %c1, ^case2, ^bad1
  block ^bad1:
    return i32 2
  block ^case2:
    %r2 = call i64 @total(%from, 3, 20, 2, 17)
    %c2 = cmp eq i64 %r2, -1510047331672018518
    branch %c2, ^case3, ^bad2
  block ^bad2:
    return i32 3
  block ^case3:
    %r3 = call i64 @total(%from, -4, 23, 6, 15)
    %c3 = cmp eq i64 %r3, 354708172094189618
    branch %c3, ^case4, ^bad3
  block ^bad3:
    return i32 4
  block ^case4:
    %r4 = call i64 @within(%from, 2, 30, 40)
    %c4 = cmp eq i64 %r4, -4434811374546306513
    branch %c4, ^case5, ^bad4
  block ^bad4:
    return i32 5
  block ^case5:
    %r5 = call i64 @within(%from, 9, 30, 20)
    %c5 = cmp eq i64 %r5, 7374573035
    branch %c5, ^case6, ^bad5
  block ^bad5:
    return i32 6
  block ^case6:
    %r6 = call i64 @some(%from, 6, 33)
    %c6 = cmp eq i64 %r6, 1469776352932028518
    branch %c6, ^case7, ^bad6
  block ^bad6:
    return i32 7
  block ^case7:
    return i32 0
}
