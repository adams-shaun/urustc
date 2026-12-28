# Fold at least one of the two short calls around sixteen long ones.
declare function @side(%v : i32) -> i32
function @fold(%x : i32, %mode : i32) -> i32 {
  block ^0:
    %bit = binary and i32 %mode, 31
    %zero = cmp eq i32 %bit, 0
    branch %zero, ^1, ^2
  block ^1:
    %q = call i32 @side(%x)
    return i32 %q
  block ^2:
    %s0 = call i32 @side(%x)
    %s1 = call i32 @side(%s0)
    %s2 = call i32 @side(%s1)
    %s3 = call i32 @side(%s2)
    %s4 = call i32 @side(%s3)
    %s5 = call i32 @side(%s4)
    %s6 = call i32 @side(%s5)
    %s7 = call i32 @side(%s6)
    %s8 = call i32 @side(%s7)
    %s9 = call i32 @side(%s8)
    %s10 = call i32 @side(%s9)
    %s11 = call i32 @side(%s10)
    %s12 = call i32 @side(%s11)
    %s13 = call i32 @side(%s12)
    %s14 = call i32 @side(%s13)
    %s15 = call i32 @side(%s14)
    %s16 = call i32 @side(%s15)
    %s17 = call i32 @side(%s16)
    %s18 = call i32 @side(%s17)
    %s19 = call i32 @side(%s18)
    %s20 = call i32 @side(%s19)
    %s21 = call i32 @side(%s20)
    %s22 = call i32 @side(%s21)
    %s23 = call i32 @side(%s22)
    %s24 = call i32 @side(%s23)
    %s25 = call i32 @side(%s24)
    %s26 = call i32 @side(%s25)
    %s27 = call i32 @side(%s26)
    %s28 = call i32 @side(%s27)
    %s29 = call i32 @side(%s28)
    %s30 = call i32 @side(%s29)
    %s31 = call i32 @side(%s30)
    %s32 = call i32 @side(%s31)
    %s33 = call i32 @side(%s32)
    %s34 = call i32 @side(%s33)
    %s35 = call i32 @side(%s34)
    %s36 = call i32 @side(%s35)
    %s37 = call i32 @side(%s36)
    %s38 = call i32 @side(%s37)
    %s39 = call i32 @side(%s38)
    %s40 = call i32 @side(%s39)
    %s41 = call i32 @side(%s40)
    %s42 = call i32 @side(%s41)
    %s43 = call i32 @side(%s42)
    return i32 %s43
}
function @user(%x : i32) -> i32 {
  block ^0:
    %v0 = call i32 @fold(%x, 0)
    %v1 = call i32 @fold(%v0, 1)
    %v2 = call i32 @fold(%v1, 2)
    %v3 = call i32 @fold(%v2, 3)
    %v4 = call i32 @fold(%v3, 4)
    %v5 = call i32 @fold(%v4, 5)
    %v6 = call i32 @fold(%v5, 6)
    %v7 = call i32 @fold(%v6, 7)
    %v8 = call i32 @fold(%v7, 8)
    %v9 = call i32 @fold(%v8, 9)
    %v10 = call i32 @fold(%v9, 10)
    %v11 = call i32 @fold(%v10, 11)
    %v12 = call i32 @fold(%v11, 12)
    %v13 = call i32 @fold(%v12, 13)
    %v14 = call i32 @fold(%v13, 14)
    %v15 = call i32 @fold(%v14, 15)
    %v16 = call i32 @fold(%v15, 16)
    %v17 = call i32 @fold(%v16, 0)
    return i32 %v17
}
