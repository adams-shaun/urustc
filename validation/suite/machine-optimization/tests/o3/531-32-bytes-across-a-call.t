# Vectors of 32 bytes on their way through a function: in a loop that exchanges
# two of them, across a call, in memory at any address and as an exchange of
# halves. A call may destroy the upper half of every register, so one that is
# live across it needs a home of 32 bytes.
assembly @identify att none 1 0 1 6 {
operand i32 -1 0 2 0 0 {
 alternative 1 0 -1 {
group (eax:0)
}
}
operand i32 -1 1 2 0 0 {
 alternative 1 0 -1 {
group (r10d:0)
}
}
operand i32 -1 2 2 0 0 {
 alternative 1 0 -1 {
group (ecx:0)
}
}
operand i32 -1 3 2 0 0 {
 alternative 1 0 -1 {
group (edx:0)
}
}
operand i32 4 -1 1 0 0 {
 alternative 0 0 0 {
}
}
operand i32 5 -1 1 0 0 {
 alternative 0 0 2 {
}
}
text "xchgq %rbx, %r10; cpuid; xchgq %rbx, %r10"
}

global @text : obj<64x16> = {
  i64 506097522914230528
  i64 1084818905618843912
  i64 1663540288323457296
  i64 2242261671028070680
  i64 2820983053732684064
  i64 3399704436437297448
  i64 3978425819141910832
  i64 4557147201846524216
}

global @out : obj<40x16> = {
  zero 40
}

function @sum(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q1 = index i64 %p, 1
    %b = load i64 %q1
    %q2 = index i64 %p, 2
    %c = load i64 %q2
    %q3 = index i64 %p, 3
    %d = load i64 %q3
    %s1 = binary mul i64 %a, 3
    %s2 = binary add i64 %s1, %b
    %s3 = binary mul i64 %s2, 5
    %s4 = binary add i64 %s3, %c
    %s5 = binary mul i64 %s4, 7
    %s6 = binary add i64 %s5, %d
    return i64 %s6
}

# Two vectors change places each time round.
function @turn(%p : ptr, %n : i64) -> i64 [avx2=yes, no_inline=yes] {
  slot $kept : obj<32x16>
  block ^entry:
    %q = index i8 %p, 32
    %a0 = load v256 %p
    %b0 = load v256 %q
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %i1]
    %a = phi v256 [^entry: %a0, ^loop: %b]
    %b = phi v256 [^entry: %b0, ^loop: %a2]
    %a2 = vector v256 paddb %a, %b
    %i1 = binary add i64 %i, 1
    %more = cmp ult i64 %i1, %n
    branch %more, ^loop, ^done
  block ^done:
    %at = addr $kept
    store v256 %a, %at
    %first = call i64 @sum(%at)
    store v256 %b, %at
    %second = call i64 @sum(%at)
    %again = vector v256 pxor %a, %b
    store v256 %again, %at
    %third = call i64 @sum(%at)
    %x = binary mul i64 %first, 11
    %y = binary add i64 %x, %second
    %z = binary mul i64 %y, 13
    %r = binary add i64 %z, %third
    return i64 %r
}

function @halves(%p : ptr, %to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    %q = index i8 %p, 32
    %a = load v256 %p
    %b = load v256 %q
    # The upper half of a, then the lower half of b.
    %m = vector vperm2i128 %a, %b, 33
    %l = vector low %m
    %h = vector high %m
    %s = vector pxor %l, %h
    %odd = index i8 %to, 3
    store v256 %m, %odd
    %zero = vector v256 pcmpgtb %m, 0
    %mask = vector v256 pmovmskb %zero
    %at = index i8 %to, 36
    store i32 %mask, %at
    return void
}

# Bit 5 of `ebx` in leaf 7 is AVX2. Bits 27 and 12 of `ecx` in leaf 1 say that
# the system saves the registers and that there is FMA, which came with AVX2.
function @has_avx2() -> i1 [no_inline=yes] {
  slot $a : i32
  slot $b : i32
  slot $c : i32
  slot $d : i32
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %pc = addr $c
    %pd = addr $d
    asm @identify(%pa, %pb, %pc, %pd, 0, 0)
    %leaves = load i32 %pa
    %seven = cmp uge i32 %leaves, 7
    branch %seven, ^ask, ^no
  block ^ask:
    asm @identify(%pa, %pb, %pc, %pd, 1, 0)
    %one = load i32 %pc
    %saved = binary and i32 %one, 134221824
    %all = cmp eq i32 %saved, 134221824
    asm @identify(%pa, %pb, %pc, %pd, 7, 0)
    %extended = load i32 %pb
    %bit = binary and i32 %extended, 32
    %there = cmp ne i32 %bit, 0
    %both = select i1 %all, %there, 0
    return i1 %both
  block ^no:
    return i1 0
}

function @main() -> i32 {
  block ^entry:
    %ready = call i1 @has_avx2()
    branch %ready, ^run, ^good
  block ^run:
    %t = addr @text
    %o = addr @out
    %turned = call i64 @turn(%t, 5)
    %right = cmp eq i64 %turned, -6536782844983304320
    branch %right, ^then, ^wrong
  block ^then:
    call void @halves(%t, %o)
    %odd = index i8 %o, 3
    %sum = call i64 @sum(%odd)
    %same = cmp eq i64 %sum, -403686533131698464
    branch %same, ^last, ^wrong
  block ^last:
    %at = index i8 %o, 36
    %mask = load u32 %at
    %full = cmp eq u32 %mask, 4294967295
    branch %full, ^good, ^wrong
  block ^wrong:
    return i32 1
  block ^good:
    return i32 0
}
