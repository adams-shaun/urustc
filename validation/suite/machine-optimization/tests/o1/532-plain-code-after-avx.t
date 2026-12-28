# Only @wide may use AVX. @before and @after have the same body, which names no
# other function and no data, so they must have the same machine code: what holds
# for one function must not reach the next one. The program compares the bytes of
# both. It never runs @wide, so any processor can run it.
global @in : obj<32x8> = {
  i64 1
  i64 2
  i64 3
  i64 4
}
global @out : obj<32x8> = {
  zero 32
}

function @before(%to : ptr, %from : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load v128 %from
    %q = index i8 %from, 16
    %b = load v128 %q
    %s = vector paddd %a, %b
    %d = vector psubd %b, %a
    store v128 %s, %to
    %p = index i8 %to, 16
    store v128 %d, %p
    return void
}

function @wide(%to : ptr, %from : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v256 %from
    %s = vector v256 paddd %a, %a
    store v256 %s, %to
    return void
}

function @after(%to : ptr, %from : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load v128 %from
    %q = index i8 %from, 16
    %b = load v128 %q
    %s = vector paddd %a, %b
    %d = vector psubd %b, %a
    store v128 %s, %to
    %p = index i8 %to, 16
    store v128 %d, %p
    return void
}

function @main(%count : i32) -> i32 {
  block ^entry:
    call void @before(@out, @in)
    call void @after(@out, @in)
    %many = cmp ugt i32 %count, 1000000
    branch %many, ^run, ^start
  block ^run:
    call void @wide(@out, @in)
    jump ^start
  block ^start:
    %x = copy ptr @before
    %y = copy ptr @after
    jump ^loop
  block ^loop:
    %at = phi i64 [^start: 0, ^same: %next]
    %px = index i8 %x, %at
    %py = index i8 %y, %at
    %bx = load u8 %px
    %by = load u8 %py
    %equal = cmp eq u8 %bx, %by
    branch %equal, ^same, ^bad
  block ^same:
    %next = binary add i64 %at, 1
    %more = cmp ult i64 %next, 24
    branch %more, ^loop, ^good
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
