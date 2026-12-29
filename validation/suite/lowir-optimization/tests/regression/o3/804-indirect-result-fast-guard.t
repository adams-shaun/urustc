# A function returning through an indirect result parameter can still have a
# clean fast-return guard (like Vec::clone's overflow and empty-length checks)
# while its slow path carries exception cleanup. At O3, partial inlining copies
# the fast guard into the caller and leaves the slow path and its cleanup behind
# the call. A callee that writes the indirect result before branching must not
# be partial-inlined.

global @slow_calls : obj<8x8> = {
  zero 8
}

function @bump_slow(%out : ptr, %src : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %c = load i64 @slow_calls
    %next = binary add i64 %c, 1
    store i64 %next, @slow_calls
    %v = load i64 %src
    store i64 %v, %out
    %o8 = index i8 %out, 8
    store i64 %n, %o8
    %o16 = index i8 %out, 16
    store i64 %n, %o16
    return void
}

function @recover() -> void [no_inline=yes] {
  block ^entry:
    return void
}

function @clone_vec(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=24], %src : ptr) -> void {
  block ^entry:
    %len_ptr = index i8 %src, 16
    %len = load i64 %len_ptr
    %too_big = cmp ugt i64 %len, 1000000
    branch %too_big, ^overflow, ^check_empty

  block ^check_empty:
    %empty = cmp eq i64 %len, 0
    branch %empty, ^fast, ^slow

  block ^fast:
    store i64 0, %out
    %o8 = index i8 %out, 8
    store i64 8, %o8
    %o16 = index i8 %out, 16
    store i64 0, %o16
    return void

  block ^overflow:
    call void @bump_slow(%out, %src, 999)
    return void

  block ^slow:
    eh_cleanup ^cleanup
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    eh_end
    return void

  block ^cleanup:
    call void @recover()
    resume
}

function @dirty_entry(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=24], %src : ptr) -> void {
  block ^entry:
    store i64 7, %out
    %len_ptr = index i8 %src, 16
    %len = load i64 %len_ptr
    %empty = cmp eq i64 %len, 0
    branch %empty, ^fast, ^slow

  block ^fast:
    %o8 = index i8 %out, 8
    store i64 8, %o8
    %o16 = index i8 %out, 16
    store i64 0, %o16
    return void

  block ^slow:
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    call void @bump_slow(%out, %src, %len)
    return void
}

function @call_clone(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    call void @clone_vec(%dst, %src)
    return void
}

function @call_dirty(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    call void @dirty_entry(%dst, %src)
    return void
}

function @main() -> i32 [role=entry] {
  slot $empty : obj<24x8>
  slot $full : obj<24x8>
  slot $out1 : obj<24x8>
  slot $out2 : obj<24x8>
  slot $out3 : obj<24x8>

  block ^entry:
    %pe = addr $empty
    store i64 11, %pe
    %pe8 = index i8 %pe, 8
    store i64 0, %pe8
    %pe16 = index i8 %pe, 16
    store i64 0, %pe16

    %pf = addr $full
    store i64 42, %pf
    %pf8 = index i8 %pf, 8
    store i64 3, %pf8
    %pf16 = index i8 %pf, 16
    store i64 3, %pf16

    %o1 = addr $out1
    call void @call_clone(%o1, %pe)
    %o1_p = index i8 %o1, 8
    %v1 = load i64 %o1_p
    %c1 = load i64 @slow_calls

    %o2 = addr $out2
    call void @call_clone(%o2, %pf)
    %v2 = load i64 %o2
    %c2 = load i64 @slow_calls

    %o3 = addr $out3
    call void @call_dirty(%o3, %pe)
    %v3 = load i64 %o3

    %ok1 = cmp eq i64 %v1, 8
    %ok2 = cmp eq i64 %c1, 0
    %ok3 = cmp eq i64 %v2, 42
    %ok4 = cmp eq i64 %c2, 8
    %ok5 = cmp eq i64 %v3, 7
    %a0 = binary and i1 %ok1, %ok2
    %a1 = binary and i1 %ok3, %ok4
    %a2 = binary and i1 %a0, %a1
    %all = binary and i1 %a2, %ok5
    %z = convert zext i32 i1 %all
    %res = binary sub i32 1, %z
    return i32 %res
}
