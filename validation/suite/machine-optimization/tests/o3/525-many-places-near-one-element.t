# Each of 12 numbers is read at `%row + 4 * %at` and a different distance. All of
# them stay in registers until the end, so few are left for the address. Its
# base and its index are two values; their sum is one, and serves every load.
global @cells : obj<80x4> = {
  u32 1
  u32 4
  u32 7
  u32 10
  u32 13
  u32 16
  u32 2
  u32 5
  u32 8
  u32 11
  u32 14
  u32 17
  u32 3
  u32 6
  u32 9
  u32 12
  u32 15
  u32 1
  u32 4
  u32 7
}
function @mix(%row : ptr, %at : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %place = index u32 %row, %at
    %v0 = load u32 %place
    %p1 = index i8 %place, 4
    %v1 = load u32 %p1
    %p2 = index i8 %place, 8
    %v2 = load u32 %p2
    %p3 = index i8 %place, 12
    %v3 = load u32 %p3
    %p4 = index i8 %place, 16
    %v4 = load u32 %p4
    %p5 = index i8 %place, 20
    %v5 = load u32 %p5
    %p6 = index i8 %place, 24
    %v6 = load u32 %p6
    %p7 = index i8 %place, 28
    %v7 = load u32 %p7
    %p8 = index i8 %place, 32
    %v8 = load u32 %p8
    %p9 = index i8 %place, 36
    %v9 = load u32 %p9
    %p10 = index i8 %place, 40
    %v10 = load u32 %p10
    %p11 = index i8 %place, 44
    %v11 = load u32 %p11
    %m11 = binary mul u32 %v0, %v11
    %s11 = binary xor u32 %m11, 11
    %m10 = binary mul u32 %s11, %v10
    %s10 = binary xor u32 %m10, 10
    %m9 = binary mul u32 %s10, %v9
    %s9 = binary xor u32 %m9, 9
    %m8 = binary mul u32 %s9, %v8
    %s8 = binary xor u32 %m8, 8
    %m7 = binary mul u32 %s8, %v7
    %s7 = binary xor u32 %m7, 7
    %m6 = binary mul u32 %s7, %v6
    %s6 = binary xor u32 %m6, 6
    %m5 = binary mul u32 %s6, %v5
    %s5 = binary xor u32 %m5, 5
    %m4 = binary mul u32 %s5, %v4
    %s4 = binary xor u32 %m4, 4
    %m3 = binary mul u32 %s4, %v3
    %s3 = binary xor u32 %m3, 3
    %m2 = binary mul u32 %s3, %v2
    %s2 = binary xor u32 %m2, 2
    %m1 = binary mul u32 %s2, %v1
    %s1 = binary xor u32 %m1, 1
    %e0 = binary add u32 %s1, %v0
    %f0 = binary mul u32 %e0, 31
    %e1 = binary add u32 %f0, %v1
    %f1 = binary mul u32 %e1, 31
    %e2 = binary add u32 %f1, %v2
    %f2 = binary mul u32 %e2, 31
    %e3 = binary add u32 %f2, %v3
    %f3 = binary mul u32 %e3, 31
    %e4 = binary add u32 %f3, %v4
    %f4 = binary mul u32 %e4, 31
    %e5 = binary add u32 %f4, %v5
    %f5 = binary mul u32 %e5, 31
    %e6 = binary add u32 %f5, %v6
    %f6 = binary mul u32 %e6, 31
    %e7 = binary add u32 %f6, %v7
    %f7 = binary mul u32 %e7, 31
    %e8 = binary add u32 %f7, %v8
    %f8 = binary mul u32 %e8, 31
    %e9 = binary add u32 %f8, %v9
    %f9 = binary mul u32 %e9, 31
    %e10 = binary add u32 %f9, %v10
    %f10 = binary mul u32 %e10, 31
    %e11 = binary add u32 %f10, %v11
    %f11 = binary mul u32 %e11, 31
    return u32 %f11
}

# A control: two loads can both name the base and the index.
function @two(%row : ptr, %at : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %place = index u32 %row, %at
    %a = load u32 %place
    %next = index i8 %place, 4
    %b = load u32 %next
    %difference = binary sub u32 %a, %b
    return u32 %difference
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %row = addr @cells
    %mixed = call u32 @mix(%row, 5)
    %a = cmp ne u32 %mixed, 3401585051
    %two = call u32 @two(%row, 5)
    %b = cmp ne u32 %two, 14
    %wrong = binary or i64 %a, %b
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
