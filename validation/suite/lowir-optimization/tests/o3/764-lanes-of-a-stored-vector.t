# A vector is stored in an array. Straight-line code shifts its eight numbers one
# at a time and stores them in another array, which is loaded as a vector.

# The upper halves of the sums, added to %from.
function @halves(%from : ptr, %by : ptr) -> i64 [no_inline=yes] {
  slot $sums : obj<16x2>
  slot $shifted : obj<16x2>

  block ^entry:
    %sums = addr $sums
    %shifted = addr $shifted
    %numbers = load v128 %from
    %more = load v128 %by
    %sum = vector paddw %numbers, %more
    store v128 %sum, %sums
    %r0 = index u16 %sums, 0
    %c0 = load u16 %r0
    %d0 = binary ushr u16 %c0, 8
    %r1 = index u16 %sums, 1
    %c1 = load u16 %r1
    %d1 = binary ushr u16 %c1, 8
    %r2 = index u16 %sums, 2
    %c2 = load u16 %r2
    %d2 = binary ushr u16 %c2, 8
    %r3 = index u16 %sums, 3
    %c3 = load u16 %r3
    %d3 = binary ushr u16 %c3, 8
    %r4 = index u16 %sums, 4
    %c4 = load u16 %r4
    %d4 = binary ushr u16 %c4, 8
    %r5 = index u16 %sums, 5
    %c5 = load u16 %r5
    %d5 = binary ushr u16 %c5, 8
    %r6 = index u16 %sums, 6
    %c6 = load u16 %r6
    %d6 = binary ushr u16 %c6, 8
    %r7 = index u16 %sums, 7
    %c7 = load u16 %r7
    %d7 = binary ushr u16 %c7, 8
    %t0 = index u16 %shifted, 0
    store u16 %d0, %t0
    %t1 = index u16 %shifted, 1
    store u16 %d1, %t1
    %t2 = index u16 %shifted, 2
    store u16 %d2, %t2
    %t3 = index u16 %shifted, 3
    store u16 %d3, %t3
    %t4 = index u16 %shifted, 4
    store u16 %d4, %t4
    %t5 = index u16 %shifted, 5
    store u16 %d5, %t5
    %t6 = index u16 %shifted, 6
    store u16 %d6, %t6
    %t7 = index u16 %shifted, 7
    store u16 %d7, %t7
    %upper = load v128 %shifted
    %result = vector paddw %upper, %numbers
    %swapped = vector pshufd %result, 78
    %both = vector paddw %result, %swapped
    %half = vector toi64 %both
    return i64 %half
}

# Another function writes one of the sums in between.
function @changed(%from : ptr, %by : ptr) -> i64 [no_inline=yes] {
  slot $sums : obj<16x2>
  slot $shifted : obj<16x2>

  block ^entry:
    %sums = addr $sums
    %shifted = addr $shifted
    %numbers = load v128 %from
    %more = load v128 %by
    %sum = vector paddw %numbers, %more
    store v128 %sum, %sums
    call void @clear_third(%sums)
    %r0 = index u16 %sums, 0
    %c0 = load u16 %r0
    %d0 = binary ushr u16 %c0, 8
    %r1 = index u16 %sums, 1
    %c1 = load u16 %r1
    %d1 = binary ushr u16 %c1, 8
    %r2 = index u16 %sums, 2
    %c2 = load u16 %r2
    %d2 = binary ushr u16 %c2, 8
    %r3 = index u16 %sums, 3
    %c3 = load u16 %r3
    %d3 = binary ushr u16 %c3, 8
    %r4 = index u16 %sums, 4
    %c4 = load u16 %r4
    %d4 = binary ushr u16 %c4, 8
    %r5 = index u16 %sums, 5
    %c5 = load u16 %r5
    %d5 = binary ushr u16 %c5, 8
    %r6 = index u16 %sums, 6
    %c6 = load u16 %r6
    %d6 = binary ushr u16 %c6, 8
    %r7 = index u16 %sums, 7
    %c7 = load u16 %r7
    %d7 = binary ushr u16 %c7, 8
    %t0 = index u16 %shifted, 0
    store u16 %d0, %t0
    %t1 = index u16 %shifted, 1
    store u16 %d1, %t1
    %t2 = index u16 %shifted, 2
    store u16 %d2, %t2
    %t3 = index u16 %shifted, 3
    store u16 %d3, %t3
    %t4 = index u16 %shifted, 4
    store u16 %d4, %t4
    %t5 = index u16 %shifted, 5
    store u16 %d5, %t5
    %t6 = index u16 %shifted, 6
    store u16 %d6, %t6
    %t7 = index u16 %shifted, 7
    store u16 %d7, %t7
    %upper = load v128 %shifted
    %result = vector paddw %upper, %numbers
    %swapped = vector pshufd %result, 78
    %both = vector paddw %result, %swapped
    %half = vector toi64 %both
    return i64 %half
}

function @clear_third(%sums : ptr) -> void [no_inline=yes] {
  block ^entry:
    %place = index u16 %sums, 2
    store u16 0, %place
    return void
}

global @numbers : obj<16x16> [binding=internal] = {
  u16 0
  u16 1
  u16 256
  u16 1000
  u16 4096
  u16 65000
  u16 65280
  u16 40000
}

global @steps : obj<16x16> [binding=internal] = {
  u16 255
  u16 255
  u16 300
  u16 7
  u16 60000
  u16 1
  u16 255
  u16 9
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %from = addr @numbers
    %by = addr @steps
    %halves = call i64 @halves(%from, %by)
    %changed = call i64 @changed(%from, %by)
    %a0 = cmp eq i64 %halves, -6861514399192510214
    %a1 = cmp eq i64 %changed, -6861514407782444806
    %good = binary and i1 %a0, %a1
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
