# A load of a floating number clears the rest of its register, so it makes the
# lowest lane of a vector by itself.
function @loaded(%to : ptr, %x : ptr, %y : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load f64 %x
    %va = vector fromf64 %a
    %b = load f64 %y
    %vb = vector fromf64 %b
    %s = vector addps %va, %vb
    %r = vector tof64 %s
    store f64 %r, %to
    return void
}

# These registers may hold other bits above the number. All lanes are stored, so
# they have to go.
function @given(%to : ptr, %x : f64) -> void [no_inline=yes] {
  block ^entry:
    %v = vector fromf64 %x
    store v128 %v, %to
    return void
}
# Here only the lower half is stored, so what is above does not matter.
function @paired(%to : ptr, %x : f32, %y : f32, %z : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = vector fromf32 %x
    %b = vector fromf32 %y
    %p = vector unpcklps %a, %b
    %c = load f64 %z
    %q = vector fromf64 %c
    %m = vector mulps %p, %q
    %r = vector tof64 %m
    store f64 %r, %to
    return void
}
# And here it does.
function @paired_whole(%to : ptr, %x : f32, %y : f32) -> void [no_inline=yes] {
  block ^entry:
    %a = vector fromf32 %x
    %b = vector fromf32 %y
    %p = vector unpcklps %a, %b
    %m = vector addps %p, %p
    store v128 %m, %to
    return void
}

# A number whose register has a second one above it.
function @upper(%x : ptr) -> f64 [no_inline=yes] {
  block ^entry:
    %v = load v128 %x
    %s = vector addpd %v, %v
    %r = vector tof64 %s
    return f64 %r
}

global @in : obj<16x16> [binding=internal] = {
  f32 1.0
  f32 2.0
  f32 3.0
  f32 4.0
}
function @main() -> i32 {
  slot $out : obj<16x16>
  slot $two : obj<8x8>
  block ^entry:
    %in = addr @in
    %in8 = index u8 %in, 8
    %out = addr $out
    %out8 = index u8 %out, 8
    %two = addr $two
    call void @loaded(%two, %in, %in8)
    %x0 = load f32 %two
    %two4 = index u8 %two, 4
    %x1 = load f32 %two4
    %c0 = cmp eq f32 %x0, 4.0
    %c1 = cmp eq f32 %x1, 6.0
    %first = binary and i32 %c0, %c1
    %u = call f64 @upper(%in)
    call void @given(%out, %u)
    %low = load i64 %out
    %high = load i64 %out8
    %c2 = cmp ne i64 %low, 0
    %c3 = cmp eq i64 %high, 0
    %second = binary and i32 %c2, %c3
    call void @paired(%two, 5.0, 7.0, %in8)
    %y0 = load f32 %two
    %y1 = load f32 %two4
    %c4 = cmp eq f32 %y0, 15.0
    %c5 = cmp eq f32 %y1, 28.0
    %third = binary and i32 %c4, %c5
    call void @paired_whole(%out, 5.0, 7.0)
    %z0 = load f32 %out
    %h = load i64 %out8
    %c6 = cmp eq f32 %z0, 10.0
    %c7 = cmp eq i64 %h, 0
    %fourth = binary and i32 %c6, %c7
    %one = binary and i32 %first, %second
    %two_more = binary and i32 %third, %fourth
    %all = binary and i32 %one, %two_more
    %r = binary xor i32 %all, 1
    return i32 %r
}
