# The assembly block clears the upper halves of all vector registers. That is
# fine while a sum is in two halves of 16 bytes. Once it has one register of 32
# bytes, the block has to go. A function without such a register keeps it.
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

assembly @clear intel none 1 0 0 0 {
  text "vzeroupper"
}

global @words : obj<12x8> [binding=internal] = {
  i64 1
  i64 2
  i64 5
  i64 10
  i64 17
  i64 26
  i64 37
  i64 50
  i64 65
  i64 82
  i64 101
  i64 122
}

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

function @sum(%words : ptr, %size : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %next]
    %low_sum = phi v128 [^entry: 0, ^loop: %low_new]
    %high_sum = phi v128 [^entry: 0, ^loop: %high_new]
    %p = index i8 %words, %at
    %low = load v128 %p
    %q = index i8 %p, 16
    %high = load v128 %q
    %low_new = vector paddq %low_sum, %low
    %high_new = vector paddq %high_sum, %high
    asm @clear()
    %next = binary add i64 %at, 32
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^done
  block ^done:
    %both = vector paddq %low_new, %high_new
    %upper = vector pshufd %both, 78
    %all = vector paddq %both, %upper
    %r = vector toi64 %all
    return i64 %r
}

function @sum_in_halves(%words : ptr, %size : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi v128 [^entry: 0, ^loop: %new]
    %p = index i8 %words, %at
    %two = load v128 %p
    %new = vector paddq %sum, %two
    asm @clear()
    %next = binary add i64 %at, 16
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^done
  block ^done:
    %upper = vector pshufd %new, 78
    %all = vector paddq %new, %upper
    %r = vector toi64 %all
    return i64 %r
}

function @main() -> i32 {
  block ^entry:
    %ready = call i1 @has_avx2()
    branch %ready, ^one, ^good
  block ^one:
    %s = call i64 @sum(@words, 96)
    %h = call i64 @sum_in_halves(@words, 96)
    %s_ok = cmp eq i64 %s, 518
    %h_ok = cmp eq i64 %h, 518
    %ok = select i1 %s_ok, %h_ok, 0
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
