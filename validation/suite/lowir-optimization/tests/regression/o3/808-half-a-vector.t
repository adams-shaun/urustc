# Two numbers of 32 bits side by side, or four of 16, are half a vector. They are
# read and written as eight bytes.
global @a : obj<64x8> = zero
global @b : obj<64x8> = zero

# The third number has no partner and stays alone.
function @along(%to : ptr, %x : ptr, %y : ptr, %k : f32) -> void [no_inline=yes] {
  block ^entry:
    %p0 = index f32 %x, 0
    %u0 = load f32 %p0
    %q0 = index f32 %y, 0
    %v0 = load f32 %q0
    %m0 = binary mul f32 %v0, %k
    %s0 = binary add f32 %u0, %m0
    %p1 = index f32 %x, 1
    %u1 = load f32 %p1
    %q1 = index f32 %y, 1
    %v1 = load f32 %q1
    %m1 = binary mul f32 %v1, %k
    %s1 = binary add f32 %u1, %m1
    %p2 = index f32 %x, 2
    %u2 = load f32 %p2
    %q2 = index f32 %y, 2
    %v2 = load f32 %q2
    %m2 = binary mul f32 %v2, %k
    %s2 = binary add f32 %u2, %m2
    %r0 = index f32 %to, 0
    store f32 %s0, %r0
    %r1 = index f32 %to, 1
    store f32 %s1, %r1
    %r2 = index f32 %to, 2
    store f32 %s2, %r2
    return void
}

# Five numbers of 16 bits, and only the first one is not shifted.
function @shifted(%x : ptr) -> void [no_inline=yes] {
  block ^entry:
    %p0 = index u16 %x, 0
    %u0 = load u16 %p0
    %s0 = binary add u16 %u0, 1
    store u16 %s0, %p0
    %p1 = index u16 %x, 1
    %u1 = load u16 %p1
    %s1 = binary shl u16 %u1, 1
    store u16 %s1, %p1
    %p2 = index u16 %x, 2
    %u2 = load u16 %p2
    %s2 = binary shl u16 %u2, 1
    store u16 %s2, %p2
    %p3 = index u16 %x, 3
    %u3 = load u16 %p3
    %s3 = binary shl u16 %u3, 1
    store u16 %s3, %p3
    %p4 = index u16 %x, 4
    %u4 = load u16 %p4
    %s4 = binary shl u16 %u4, 1
    store u16 %s4, %p4
    return void
}

# One of the two was just stored alone. A load of both would wait for it.
function @just_written(%to : ptr, %x : ptr, %other : ptr, %k : f32) -> void [no_inline=yes] {
  block ^entry:
    %p1 = index f32 %x, 1
    store f32 %k, %p1
    store f32 1.0, %other
    %q0 = index f32 %x, 0
    %v0 = load f32 %q0
    %m0 = binary mul f32 %v0, 3.0
    %q1 = index f32 %x, 1
    %v1 = load f32 %q1
    %m1 = binary mul f32 %v1, 3.0
    %r0 = index f32 %to, 0
    store f32 %m0, %r0
    %r1 = index f32 %to, 1
    store f32 %m1, %r1
    return void
}

# The two do different things.
function @unlike(%to : ptr, %x : ptr, %k : f32) -> void [no_inline=yes] {
  block ^entry:
    %q0 = index f32 %x, 0
    %v0 = load f32 %q0
    %m0 = binary mul f32 %v0, %k
    %q1 = index f32 %x, 1
    %v1 = load f32 %q1
    %m1 = binary sub f32 %v1, %k
    %r0 = index f32 %to, 0
    store f32 %m0, %r0
    %r1 = index f32 %to, 1
    store f32 %m1, %r1
    return void
}

# The first store may change what the second one is computed from.
function @one_by_one(%to : ptr, %x : ptr, %y : ptr) -> void [no_inline=yes] {
  block ^entry:
    %q0 = index i32 %x, 0
    %v0 = load i32 %q0
    %w0 = index i32 %y, 0
    %u0 = load i32 %w0
    %m0 = binary xor i32 %v0, %u0
    %r0 = index i32 %to, 0
    store i32 %m0, %r0
    %q1 = index i32 %x, 1
    %v1 = load i32 %q1
    %w1 = index i32 %y, 1
    %u1 = load i32 %w1
    %m1 = binary xor i32 %v1, %u1
    %r1 = index i32 %to, 1
    store i32 %m1, %r1
    return void
}

# Fills both globals with small numbers of each kind.
function @fill() -> void [no_inline=yes] {
  block ^entry:
    %a = addr @a
    %b = addr @b
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %f = convert sitofp f32 i64 %i
    %g = binary add f32 %f, 0.5
    %p = index f32 %a, %i
    store f32 %g, %p
    %h = binary mul i64 %i, 40503
    %h32 = convert trunc u32 i64 %h
    %q = index u32 %b, %i
    store u32 %h32, %q
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 16
    branch %c, ^body, ^done
  block ^done:
    return void
}
function @hash() -> i64 [no_inline=yes] {
  block ^entry:
    %a = addr @a
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %h = phi i64 [^entry: 7, ^body: %mixed]
    %p = index i64 %a, %i
    %v = load i64 %p
    %x = binary xor i64 %h, %v
    %mixed = binary mul i64 %x, 1099511628211
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 16
    branch %c, ^body, ^done
  block ^done:
    return i64 %mixed
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %a = addr @a
    %b = addr @b
    %a4 = index u8 %a, 16
    %a1 = index u8 %a, 4
    %a8 = index u8 %a, 32
    %b1 = index u8 %b, 2
    call void @fill()
    call void @along(%a8, %a, %a4, 2.5)
    %h0 = call i64 @hash()
    %t0 = cmp eq i64 %h0, 150064245106534631
    branch %t0, ^c1, ^bad0
  block ^bad0:
    return i32 1
  block ^c1:
    call void @fill()
    call void @along(%a1, %a, %a4, -1.5)
    %h1 = call i64 @hash()
    %t1 = cmp eq i64 %h1, -4984374495381427993
    branch %t1, ^c2, ^bad1
  block ^bad1:
    return i32 2
  block ^c2:
    call void @fill()
    call void @shifted(%b)
    %h2 = call i64 @hash()
    %t2 = cmp eq i64 %h2, 3365385716266825680
    branch %t2, ^c3, ^bad2
  block ^bad2:
    return i32 3
  block ^c3:
    call void @fill()
    call void @shifted(%b1)
    %h3 = call i64 @hash()
    %t3 = cmp eq i64 %h3, 1677086726001390701
    branch %t3, ^c4, ^bad3
  block ^bad3:
    return i32 4
  block ^c4:
    call void @fill()
    call void @just_written(%a8, %a, %a4, 9.0)
    %h4 = call i64 @hash()
    %t4 = cmp eq i64 %h4, -3059983408862730009
    branch %t4, ^c5, ^bad4
  block ^bad4:
    return i32 5
  block ^c5:
    call void @fill()
    call void @just_written(%a8, %a, %a, 9.0)
    %h5 = call i64 @hash()
    %t5 = cmp eq i64 %h5, 5558056799031388391
    branch %t5, ^c6, ^bad5
  block ^bad5:
    return i32 6
  block ^c6:
    call void @fill()
    call void @unlike(%a8, %a, 2.0)
    %h6 = call i64 @hash()
    %t6 = cmp eq i64 %h6, -3885517587316610841
    branch %t6, ^c7, ^bad6
  block ^bad6:
    return i32 7
  block ^c7:
    call void @fill()
    call void @one_by_one(%a, %b, %a4)
    %h7 = call i64 @hash()
    %t7 = cmp eq i64 %h7, -395544064459675417
    branch %t7, ^c8, ^bad7
  block ^bad7:
    return i32 8
  block ^c8:
    call void @fill()
    call void @one_by_one(%a1, %a, %b)
    %h8 = call i64 @hash()
    %t8 = cmp eq i64 %h8, 6280266831910082038
    branch %t8, ^good, ^bad8
  block ^bad8:
    return i32 9
  block ^good:
    return i32 0
}
