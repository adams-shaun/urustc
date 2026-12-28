# A function with `avx2` metadata may keep 32 bytes in one register. Two halves
# that meet in a mask, in neighbouring stores or in a loop then take one
# instruction each where two did the same.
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

# The place of the first byte that is `needle`, 32 bytes at a time.
function @find(%text : ptr, %size : i64, %needle : ptr) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %n = load v128 %needle
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^more: %next]
    %p = index i8 %text, %at
    %low = load v128 %p
    %q = index i8 %p, 16
    %high = load v128 %q
    %low_same = vector pcmpeqb %low, %n
    %high_same = vector pcmpeqb %n, %high
    %low_mask = vector pmovmskb %low_same
    %high_mask = vector pmovmskb %high_same
    %low_bits = convert zext i64 i32 %low_mask
    %high_bits = convert zext i64 i32 %high_mask
    %high_part = binary shl i64 %high_bits, 16
    %bits = binary or i64 %low_bits, %high_part
    %found = cmp ne i64 %bits, 0
    branch %found, ^hit, ^more
  block ^more:
    %next = binary add i64 %at, 32
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^none
  block ^hit:
    %first = unary ctz i64 %bits
    %place = binary add i64 %at, %first
    return i64 %place
  block ^none:
    return i64 -1
}

# The stores of the halves are neighbours, the upper one first.
function @turn(%out : ptr, %in : ptr, %size : i64, %by : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %b = load v128 %by
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %next]
    %p = index i8 %in, %at
    %low = load v128 %p
    %q = index i8 %p, 16
    %high = load v128 %q
    %low_new = vector pxor %low, %b
    %high_new = vector pxor %high, %b
    %to = index i8 %out, %at
    %to_high = index i8 %to, 16
    store v128 %high_new, %to_high
    store v128 %low_new, %to
    %next = binary add i64 %at, 32
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^done
  block ^done:
    return void
}

# The byte before each byte comes from the other half, or from the round before.
function @doubled(%text : ptr, %size : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^more: %next]
    %last = phi v128 [^entry: 0, ^more: %high]
    %p = index i8 %text, %at
    %low = load v128 %p
    %q = index i8 %p, 16
    %high = load v128 %q
    %low_before = vector palignr %low, %last, 15
    %high_before = vector palignr %high, %low, 15
    %low_same = vector pcmpeqb %low, %low_before
    %high_same = vector pcmpeqb %high, %high_before
    %low_mask = vector pmovmskb %low_same
    %high_mask = vector pmovmskb %high_same
    %high_part = binary shl i32 %high_mask, 16
    %bits = binary or i32 %low_mask, %high_part
    %found = cmp ne i32 %bits, 0
    branch %found, ^hit, ^more
  block ^more:
    %next = binary add i64 %at, 32
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^none
  block ^hit:
    %first = unary ctz i32 %bits
    %wide = convert zext i64 i32 %first
    %place = binary add i64 %at, %wide
    return i64 %place
  block ^none:
    return i64 -1
}

# Every byte of 32 is zero when all bits of the mask are set. Nothing else reads
# the mask, so a test of the vector itself is enough.
function @skip_zeros(%bytes : ptr, %size : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %word = vector fromi64 0
    %zero = vector punpcklqdq %word, %word
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^more: %next]
    %p = index i8 %bytes, %at
    %low = load v128 %p
    %q = index i8 %p, 16
    %high = load v128 %q
    %low_same = vector pcmpeqb %low, %zero
    %high_same = vector pcmpeqb %high, %zero
    %low_mask = vector pmovmskb %low_same
    %high_mask = vector pmovmskb %high_same
    %low_bits = convert zext i64 i32 %low_mask
    %high_bits = convert zext i64 i32 %high_mask
    %high_part = binary shl i64 %high_bits, 16
    %bits = binary or i64 %low_bits, %high_part
    %all = cmp eq i64 %bits, 4294967295
    branch %all, ^more, ^done
  block ^more:
    %next = binary add i64 %at, 32
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^done
  block ^done:
    %end = phi i64 [^loop: %at, ^more: %next]
    return i64 %end
}

# Here the mask also says which byte is the first that is not zero.
function @first_set(%bytes : ptr, %size : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^more: %next]
    %p = index i8 %bytes, %at
    %low = load v128 %p
    %q = index i8 %p, 16
    %high = load v128 %q
    %low_same = vector pcmpeqb %low, 0
    %high_same = vector pcmpeqb %high, 0
    %low_mask = vector pmovmskb %low_same
    %high_mask = vector pmovmskb %high_same
    %low_bits = convert zext i64 i32 %low_mask
    %high_bits = convert zext i64 i32 %high_mask
    %high_part = binary shl i64 %high_bits, 16
    %bits = binary or i64 %low_bits, %high_part
    %some = cmp ne i64 %bits, 4294967295
    branch %some, ^hit, ^more
  block ^more:
    %next = binary add i64 %at, 32
    %again = cmp ult i64 %next, %size
    branch %again, ^loop, ^none
  block ^hit:
    %not = unary bitnot i64 %bits
    %first = unary ctz i64 %not
    %place = binary add i64 %at, %first
    return i64 %place
  block ^none:
    return i64 -1
}

# Both sums of the loop are one. The code after it reads the halves.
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

# A store between the loads may write what the second one reads.
function @written_between(%out : ptr, %in : ptr, %flag : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %low = load v128 %in
    store i64 7, %flag
    %q = index i8 %in, 16
    %high = load v128 %q
    store v128 %low, %out
    %to = index i8 %out, 16
    store v128 %high, %to
    return void
}

# The halves have nothing in common but the last step.
function @apart(%out : ptr, %a : ptr, %b : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %x = load v128 %a
    %y = load v128 %b
    %low = vector paddb %x, %y
    %high = vector psubb %x, %y
    store v128 %low, %out
    %to = index i8 %out, 16
    store v128 %high, %to
    return void
}

# Without the metadata there are no registers of 32 bytes.
function @plain(%out : ptr, %in : ptr) -> void [no_inline=yes] {
  block ^entry:
    %low = load v128 %in
    %q = index i8 %in, 16
    %high = load v128 %q
    %low_new = vector paddb %low, %low
    %high_new = vector paddb %high, %high
    store v128 %low_new, %out
    %to = index i8 %out, 16
    store v128 %high_new, %to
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

# abc...xyz, but with a second `i` at 61 and `#` at 79.
global @text : obj<96x1> = {
  i64 7523094288207667809
  i64 8101815670912281193
  i64 8680537053616894577
  i64 7378413942531521145
  i64 7957135325236127847
  i64 8535856707940741231
  i64 7233733597293279351
  i64 7740114811033708133
  i64 8318836189426511212
  i64 2556489296793466228
  i64 7595434461045744482
  i64 8174155843750357866
}
global @hash : obj<16x1> = {
  i64 2531906049332683555
  i64 2531906049332683555
}
global @out : obj<96x1> = {
  zero 96
}
global @zeros : obj<96x1> = {
  zero 96
}
global @flag : i64 = 0

function @main() -> i32 {
  block ^entry:
    %ready = call i1 @has_avx2()
    branch %ready, ^one, ^good
  block ^one:
    %f = call i64 @find(@text, 96, @hash)
    %f_ok = cmp eq i64 %f, 79
    branch %f_ok, ^two, ^bad
  block ^two:
    %d = call i64 @doubled(@text, 96)
    %d_ok = cmp eq i64 %d, 61
    branch %d_ok, ^three, ^bad
  block ^three:
    call void @turn(@out, @text, 96, @hash)
    %at_79 = index i8 @out, 79
    %zero = load i8 %at_79
    %at_16 = index i8 @out, 16
    %q = load i8 %at_16
    %zero_ok = cmp eq i8 %zero, 0
    %q_ok = cmp eq i8 %q, 82
    %t_ok = select i1 %zero_ok, %q_ok, 0
    branch %t_ok, ^four, ^bad
  block ^four:
    %s = call i64 @sum(@text, 96)
    %plain = call i64 @sum_of_words(@text, 12)
    %s_ok = cmp eq i64 %s, %plain
    branch %s_ok, ^five, ^bad
  block ^five:
    %inside = index i8 @text, 24
    call void @written_between(@out, @text, @flag)
    %copied_at = index i64 @out, 3
    %copied = load i64 %copied_at
    %original = load i64 %inside
    %w_ok = cmp eq i64 %copied, %original
    branch %w_ok, ^zeros, ^bad
  block ^zeros:
    %empty = call i64 @skip_zeros(@zeros, 96)
    %one = call i64 @first_set(@zeros, 96)
    %all_empty = cmp eq i64 %empty, 96
    %no_one = cmp eq i64 %one, -1
    %z_ok = select i1 %all_empty, %no_one, 0
    branch %z_ok, ^nonzero, ^bad
  block ^nonzero:
    %late = index i8 @zeros, 84
    store i8 1, %late
    %stop = call i64 @skip_zeros(@zeros, 96)
    %set = call i64 @first_set(@zeros, 96)
    %stop_ok = cmp eq i64 %stop, 64
    %set_ok = cmp eq i64 %set, 84
    %n_ok = select i1 %stop_ok, %set_ok, 0
    branch %n_ok, ^six, ^bad
  block ^six:
    call void @apart(@out, @hash, @hash)
    %sum_at = index i8 @out, 3
    %difference_at = index i8 @out, 19
    %added = load i8 %sum_at
    %taken = load i8 %difference_at
    %added_ok = cmp eq i8 %added, 70
    %taken_ok = cmp eq i8 %taken, 0
    %a_ok = select i1 %added_ok, %taken_ok, 0
    branch %a_ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}

function @sum_of_words(%words : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: 0, ^loop: %new]
    %p = index i64 %words, %at
    %word = load i64 %p
    %new = binary add i64 %sum, %word
    %next = binary add i64 %at, 1
    %again = cmp ult i64 %next, %count
    branch %again, ^loop, ^done
  block ^done:
    return i64 %new
}
