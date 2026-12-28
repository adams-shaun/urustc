# Three numbers of 32 bits come back from a call in one `i128`, which is stored
# whole. The copy takes the first twelve bytes. Once the number is two halves,
# the object has fields: each can go to its place, and the slot is not needed.
function @halved(%v : ptr) -> i128 [binding=internal, inline_hint=yes] {
  slot $r : obj<16x4>
  block ^entry:
    %x = load u32 %v
    %y_at = index i8 %v, 4
    %y = load u32 %y_at
    %z_at = index i8 %v, 8
    %z = load u32 %z_at
    %x2 = binary ushr u32 %x, 1
    %y2 = binary ushr u32 %y, 1
    %z2 = binary ushr u32 %z, 1
    store u32 %x2, $r
    %r1 = addr $r
    %r_y = index i8 %r1, 4
    store u32 %y2, %r_y
    %r_z = index i8 %r1, 8
    store u32 %z2, %r_z
    %whole = load i128 $r
    return i128 %whole
}

function @halve(%v : ptr, %to : ptr) -> void [no_inline=yes] {
  slot $s : obj<16x4>
  block ^entry:
    %r = call i128 @halved(%v)
    store i128 %r, $s
    %at = index i8 %to, 4
    copyobj 12x4 $s, %at
    return void
}

global @from : obj<12x4> [binding=internal] = {
  u32 14
  u32 4294967295
  u32 6
}
global @to : obj<20x4> [binding=internal] = {
  u32 1
  u32 1
  u32 1
  u32 1
  u32 5
}

function @main() -> i32 {
  block ^entry:
    %from = addr @from
    %to = addr @to
    call void @halve(%from, %to)
    %a = load u32 %to
    %b_at = index i8 %to, 4
    %b = load u32 %b_at
    %c_at = index i8 %to, 8
    %c = load u32 %c_at
    %d_at = index i8 %to, 12
    %d = load u32 %d_at
    %e_at = index i8 %to, 16
    %e = load u32 %e_at
    %s1 = binary mul u32 %a, 10
    %s2 = binary add u32 %s1, %b
    %s3 = binary mul u32 %s2, 10
    %s4 = binary add u32 %s3, %d
    %s5 = binary mul u32 %s4, 10
    %s6 = binary add u32 %s5, %e
    %good = cmp eq u32 %s6, 1735
    branch %good, ^then, ^bad
  block ^then:
    %good2 = cmp eq u32 %c, 2147483647
    branch %good2, ^fine, ^bad
  block ^fine:
    return i32 0
  block ^bad:
    return i32 1
}
