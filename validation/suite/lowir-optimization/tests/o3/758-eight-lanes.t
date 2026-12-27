# Eight numbers of 16 bits fit in a vector. A straight line of code that does the
# same to eight neighbours becomes one operation for each step.
global @a : obj<32x16> = {
  u16 257
  u16 4356
  u16 8455
  u16 12554
  u16 16653
  u16 20752
  u16 24851
  u16 28950
  u16 33049
  u16 37148
  u16 41247
  u16 45346
  u16 49445
  u16 53544
  u16 57643
  u16 61742
}
global @b : obj<32x16> = {
  u16 5
  u16 42
  u16 153
  u16 338
  u16 597
  u16 930
  u16 1337
  u16 1818
  u16 2373
  u16 3002
  u16 3705
  u16 4482
  u16 5333
  u16 6258
  u16 7257
  u16 8330
}
global @to : obj<64x16> = {
  zero 64
}

function @blend(%a : ptr, %b : ptr, %to : ptr [alias=exclusive]) -> void [no_inline=yes] {
  block ^entry:
    %t1 = load u16 %a
    %t2 = load u16 %b
    %t3 = binary mul u16 %t1, %t2
    %t4 = binary add u16 %t3, 255
    %t5 = binary ushr u16 %t4, 8
    %t6 = binary sub u16 %t5, %t1
    store u16 %t6, %to
    %t7 = index u16 %a, 1
    %t8 = load u16 %t7
    %t9 = index u16 %b, 1
    %t10 = load u16 %t9
    %t11 = binary mul u16 %t8, %t10
    %t12 = binary add u16 %t11, 255
    %t13 = binary ushr u16 %t12, 8
    %t14 = binary sub u16 %t13, %t8
    %t15 = index u16 %to, 1
    store u16 %t14, %t15
    %t16 = index u16 %a, 2
    %t17 = load u16 %t16
    %t18 = index u16 %b, 2
    %t19 = load u16 %t18
    %t20 = binary mul u16 %t17, %t19
    %t21 = binary add u16 %t20, 255
    %t22 = binary ushr u16 %t21, 8
    %t23 = binary sub u16 %t22, %t17
    %t24 = index u16 %to, 2
    store u16 %t23, %t24
    %t25 = index u16 %a, 3
    %t26 = load u16 %t25
    %t27 = index u16 %b, 3
    %t28 = load u16 %t27
    %t29 = binary mul u16 %t26, %t28
    %t30 = binary add u16 %t29, 255
    %t31 = binary ushr u16 %t30, 8
    %t32 = binary sub u16 %t31, %t26
    %t33 = index u16 %to, 3
    store u16 %t32, %t33
    %t34 = index u16 %a, 4
    %t35 = load u16 %t34
    %t36 = index u16 %b, 4
    %t37 = load u16 %t36
    %t38 = binary mul u16 %t35, %t37
    %t39 = binary add u16 %t38, 255
    %t40 = binary ushr u16 %t39, 8
    %t41 = binary sub u16 %t40, %t35
    %t42 = index u16 %to, 4
    store u16 %t41, %t42
    %t43 = index u16 %a, 5
    %t44 = load u16 %t43
    %t45 = index u16 %b, 5
    %t46 = load u16 %t45
    %t47 = binary mul u16 %t44, %t46
    %t48 = binary add u16 %t47, 255
    %t49 = binary ushr u16 %t48, 8
    %t50 = binary sub u16 %t49, %t44
    %t51 = index u16 %to, 5
    store u16 %t50, %t51
    %t52 = index u16 %a, 6
    %t53 = load u16 %t52
    %t54 = index u16 %b, 6
    %t55 = load u16 %t54
    %t56 = binary mul u16 %t53, %t55
    %t57 = binary add u16 %t56, 255
    %t58 = binary ushr u16 %t57, 8
    %t59 = binary sub u16 %t58, %t53
    %t60 = index u16 %to, 6
    store u16 %t59, %t60
    %t61 = index u16 %a, 7
    %t62 = load u16 %t61
    %t63 = index u16 %b, 7
    %t64 = load u16 %t63
    %t65 = binary mul u16 %t62, %t64
    %t66 = binary add u16 %t65, 255
    %t67 = binary ushr u16 %t66, 8
    %t68 = binary sub u16 %t67, %t62
    %t69 = index u16 %to, 7
    store u16 %t68, %t69
    return void
}

# The second eight results use the first eight, which are in a vector already.
function @in_turn(%a : ptr, %b : ptr, %to : ptr [alias=exclusive]) -> void [no_inline=yes] {
  block ^entry:
    %t1 = load u16 %a
    %t2 = load u16 %b
    %t3 = binary add u16 %t1, %t2
    store u16 %t3, %to
    %t4 = index u16 %a, 1
    %t5 = load u16 %t4
    %t6 = index u16 %b, 1
    %t7 = load u16 %t6
    %t8 = binary add u16 %t5, %t7
    %t9 = index u16 %to, 1
    store u16 %t8, %t9
    %t10 = index u16 %a, 2
    %t11 = load u16 %t10
    %t12 = index u16 %b, 2
    %t13 = load u16 %t12
    %t14 = binary add u16 %t11, %t13
    %t15 = index u16 %to, 2
    store u16 %t14, %t15
    %t16 = index u16 %a, 3
    %t17 = load u16 %t16
    %t18 = index u16 %b, 3
    %t19 = load u16 %t18
    %t20 = binary add u16 %t17, %t19
    %t21 = index u16 %to, 3
    store u16 %t20, %t21
    %t22 = index u16 %a, 4
    %t23 = load u16 %t22
    %t24 = index u16 %b, 4
    %t25 = load u16 %t24
    %t26 = binary add u16 %t23, %t25
    %t27 = index u16 %to, 4
    store u16 %t26, %t27
    %t28 = index u16 %a, 5
    %t29 = load u16 %t28
    %t30 = index u16 %b, 5
    %t31 = load u16 %t30
    %t32 = binary add u16 %t29, %t31
    %t33 = index u16 %to, 5
    store u16 %t32, %t33
    %t34 = index u16 %a, 6
    %t35 = load u16 %t34
    %t36 = index u16 %b, 6
    %t37 = load u16 %t36
    %t38 = binary add u16 %t35, %t37
    %t39 = index u16 %to, 6
    store u16 %t38, %t39
    %t40 = index u16 %a, 7
    %t41 = load u16 %t40
    %t42 = index u16 %b, 7
    %t43 = load u16 %t42
    %t44 = binary add u16 %t41, %t43
    %t45 = index u16 %to, 7
    store u16 %t44, %t45
    %t46 = binary shl u16 %t3, 3
    %t47 = binary xor u16 %t46, %t3
    %t48 = index u16 %to, 8
    store u16 %t47, %t48
    %t49 = binary shl u16 %t8, 3
    %t50 = binary xor u16 %t49, %t8
    %t51 = index u16 %to, 9
    store u16 %t50, %t51
    %t52 = binary shl u16 %t14, 3
    %t53 = binary xor u16 %t52, %t14
    %t54 = index u16 %to, 10
    store u16 %t53, %t54
    %t55 = binary shl u16 %t20, 3
    %t56 = binary xor u16 %t55, %t20
    %t57 = index u16 %to, 11
    store u16 %t56, %t57
    %t58 = binary shl u16 %t26, 3
    %t59 = binary xor u16 %t58, %t26
    %t60 = index u16 %to, 12
    store u16 %t59, %t60
    %t61 = binary shl u16 %t32, 3
    %t62 = binary xor u16 %t61, %t32
    %t63 = index u16 %to, 13
    store u16 %t62, %t63
    %t64 = binary shl u16 %t38, 3
    %t65 = binary xor u16 %t64, %t38
    %t66 = index u16 %to, 14
    store u16 %t65, %t66
    %t67 = binary shl u16 %t44, 3
    %t68 = binary xor u16 %t67, %t44
    %t69 = index u16 %to, 15
    store u16 %t68, %t69
    return void
}

# An element of `%a` can be in the result here, so it must be read after the
# stores before it.
function @overlapping(%a : ptr, %to : ptr) -> void [no_inline=yes] {
  block ^entry:
    %t1 = load u16 %a
    %t2 = binary mul u16 %t1, 3
    store u16 %t2, %to
    %t3 = index u16 %a, 1
    %t4 = load u16 %t3
    %t5 = binary mul u16 %t4, 3
    %t6 = index u16 %to, 1
    store u16 %t5, %t6
    %t7 = index u16 %a, 2
    %t8 = load u16 %t7
    %t9 = binary mul u16 %t8, 3
    %t10 = index u16 %to, 2
    store u16 %t9, %t10
    %t11 = index u16 %a, 3
    %t12 = load u16 %t11
    %t13 = binary mul u16 %t12, 3
    %t14 = index u16 %to, 3
    store u16 %t13, %t14
    %t15 = index u16 %a, 4
    %t16 = load u16 %t15
    %t17 = binary mul u16 %t16, 3
    %t18 = index u16 %to, 4
    store u16 %t17, %t18
    %t19 = index u16 %a, 5
    %t20 = load u16 %t19
    %t21 = binary mul u16 %t20, 3
    %t22 = index u16 %to, 5
    store u16 %t21, %t22
    %t23 = index u16 %a, 6
    %t24 = load u16 %t23
    %t25 = binary mul u16 %t24, 3
    %t26 = index u16 %to, 6
    store u16 %t25, %t26
    %t27 = index u16 %a, 7
    %t28 = load u16 %t27
    %t29 = binary mul u16 %t28, 3
    %t30 = index u16 %to, 7
    store u16 %t29, %t30
    return void
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = addr @a
    %b = addr @b
    %to = addr @to
    call void @blend(%a, %b, %to)
    %next1 = index u8 %to, 16
    call void @in_turn(%a, %b, %next1)
    %next2 = index u8 %to, 2
    call void @overlapping(%to, %next2)
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %sum = phi u32 [^entry: 7, ^round: %next]
    %place = index u8 %to, %at
    %byte = load u8 %place
    %wide = convert zext u32 u8 %byte
    %times = binary mul u32 %sum, 31
    %next = binary add u32 %times, %wide
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, 64
    branch %again, ^round, ^done

  block ^done:
    %high = binary ushr u32 %next, 11
    %both = binary xor u32 %next, %high
    %low = binary and u32 %both, 127
    return i32 %low
}
