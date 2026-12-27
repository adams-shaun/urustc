# A pixel is a word of four bytes, and a program that computes with them takes
# the bytes apart into numbers of 16 bits and puts them together again. Eight
# pixels are two vectors: a mask or a shift takes one byte out of each word, and
# interleaving puts four rows of bytes back into words.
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

function @take_apart(%pixels : ptr, %to : ptr [alias=exclusive]) -> void [no_inline=yes] {
  block ^entry:
    %t1 = load u8 %pixels
    %t2 = index u8 %pixels, 1
    %t3 = load u8 %t2
    %t4 = index u8 %pixels, 2
    %t5 = load u8 %t4
    %t6 = index u8 %pixels, 3
    %t7 = load u8 %t6
    %t8 = index u8 %pixels, 4
    %t9 = load u8 %t8
    %t10 = index u8 %pixels, 5
    %t11 = load u8 %t10
    %t12 = index u8 %pixels, 6
    %t13 = load u8 %t12
    %t14 = index u8 %pixels, 7
    %t15 = load u8 %t14
    %t16 = index u8 %pixels, 8
    %t17 = load u8 %t16
    %t18 = index u8 %pixels, 9
    %t19 = load u8 %t18
    %t20 = index u8 %pixels, 10
    %t21 = load u8 %t20
    %t22 = index u8 %pixels, 11
    %t23 = load u8 %t22
    %t24 = index u8 %pixels, 12
    %t25 = load u8 %t24
    %t26 = index u8 %pixels, 13
    %t27 = load u8 %t26
    %t28 = index u8 %pixels, 14
    %t29 = load u8 %t28
    %t30 = index u8 %pixels, 15
    %t31 = load u8 %t30
    %t32 = index u8 %pixels, 16
    %t33 = load u8 %t32
    %t34 = index u8 %pixels, 17
    %t35 = load u8 %t34
    %t36 = index u8 %pixels, 18
    %t37 = load u8 %t36
    %t38 = index u8 %pixels, 19
    %t39 = load u8 %t38
    %t40 = index u8 %pixels, 20
    %t41 = load u8 %t40
    %t42 = index u8 %pixels, 21
    %t43 = load u8 %t42
    %t44 = index u8 %pixels, 22
    %t45 = load u8 %t44
    %t46 = index u8 %pixels, 23
    %t47 = load u8 %t46
    %t48 = index u8 %pixels, 24
    %t49 = load u8 %t48
    %t50 = index u8 %pixels, 25
    %t51 = load u8 %t50
    %t52 = index u8 %pixels, 26
    %t53 = load u8 %t52
    %t54 = index u8 %pixels, 27
    %t55 = load u8 %t54
    %t56 = index u8 %pixels, 28
    %t57 = load u8 %t56
    %t58 = index u8 %pixels, 29
    %t59 = load u8 %t58
    %t60 = index u8 %pixels, 30
    %t61 = load u8 %t60
    %t62 = index u8 %pixels, 31
    %t63 = load u8 %t62
    %t64 = convert zext u16 u8 %t1
    %t65 = convert zext u16 u8 %t7
    %t66 = binary mul u16 %t64, %t65
    store u16 %t66, %to
    %t67 = convert zext u16 u8 %t9
    %t68 = convert zext u16 u8 %t15
    %t69 = binary mul u16 %t67, %t68
    %t70 = index u16 %to, 1
    store u16 %t69, %t70
    %t71 = convert zext u16 u8 %t17
    %t72 = convert zext u16 u8 %t23
    %t73 = binary mul u16 %t71, %t72
    %t74 = index u16 %to, 2
    store u16 %t73, %t74
    %t75 = convert zext u16 u8 %t25
    %t76 = convert zext u16 u8 %t31
    %t77 = binary mul u16 %t75, %t76
    %t78 = index u16 %to, 3
    store u16 %t77, %t78
    %t79 = convert zext u16 u8 %t33
    %t80 = convert zext u16 u8 %t39
    %t81 = binary mul u16 %t79, %t80
    %t82 = index u16 %to, 4
    store u16 %t81, %t82
    %t83 = convert zext u16 u8 %t41
    %t84 = convert zext u16 u8 %t47
    %t85 = binary mul u16 %t83, %t84
    %t86 = index u16 %to, 5
    store u16 %t85, %t86
    %t87 = convert zext u16 u8 %t49
    %t88 = convert zext u16 u8 %t55
    %t89 = binary mul u16 %t87, %t88
    %t90 = index u16 %to, 6
    store u16 %t89, %t90
    %t91 = convert zext u16 u8 %t57
    %t92 = convert zext u16 u8 %t63
    %t93 = binary mul u16 %t91, %t92
    %t94 = index u16 %to, 7
    store u16 %t93, %t94
    %t95 = convert zext u16 u8 %t5
    %t96 = convert zext u16 u8 %t7
    %t97 = binary mul u16 %t95, %t96
    %t98 = index u16 %to, 8
    store u16 %t97, %t98
    %t99 = convert zext u16 u8 %t13
    %t100 = convert zext u16 u8 %t15
    %t101 = binary mul u16 %t99, %t100
    %t102 = index u16 %to, 9
    store u16 %t101, %t102
    %t103 = convert zext u16 u8 %t21
    %t104 = convert zext u16 u8 %t23
    %t105 = binary mul u16 %t103, %t104
    %t106 = index u16 %to, 10
    store u16 %t105, %t106
    %t107 = convert zext u16 u8 %t29
    %t108 = convert zext u16 u8 %t31
    %t109 = binary mul u16 %t107, %t108
    %t110 = index u16 %to, 11
    store u16 %t109, %t110
    %t111 = convert zext u16 u8 %t37
    %t112 = convert zext u16 u8 %t39
    %t113 = binary mul u16 %t111, %t112
    %t114 = index u16 %to, 12
    store u16 %t113, %t114
    %t115 = convert zext u16 u8 %t45
    %t116 = convert zext u16 u8 %t47
    %t117 = binary mul u16 %t115, %t116
    %t118 = index u16 %to, 13
    store u16 %t117, %t118
    %t119 = convert zext u16 u8 %t53
    %t120 = convert zext u16 u8 %t55
    %t121 = binary mul u16 %t119, %t120
    %t122 = index u16 %to, 14
    store u16 %t121, %t122
    %t123 = convert zext u16 u8 %t61
    %t124 = convert zext u16 u8 %t63
    %t125 = binary mul u16 %t123, %t124
    %t126 = index u16 %to, 15
    store u16 %t125, %t126
    return void
}

# The bytes of `%a` lie two apart, and nothing shows that the last one is
# followed by another byte that can be read: do not load sixteen.
function @every_other(%a : ptr, %to : ptr [alias=exclusive]) -> void [no_inline=yes] {
  block ^entry:
    %t1 = load u8 %a
    %t2 = convert zext u16 u8 %t1
    store u16 %t2, %to
    %t3 = index u8 %a, 2
    %t4 = load u8 %t3
    %t5 = convert zext u16 u8 %t4
    %t6 = index u16 %to, 1
    store u16 %t5, %t6
    %t7 = index u8 %a, 4
    %t8 = load u8 %t7
    %t9 = convert zext u16 u8 %t8
    %t10 = index u16 %to, 2
    store u16 %t9, %t10
    %t11 = index u8 %a, 6
    %t12 = load u8 %t11
    %t13 = convert zext u16 u8 %t12
    %t14 = index u16 %to, 3
    store u16 %t13, %t14
    %t15 = index u8 %a, 8
    %t16 = load u8 %t15
    %t17 = convert zext u16 u8 %t16
    %t18 = index u16 %to, 4
    store u16 %t17, %t18
    %t19 = index u8 %a, 10
    %t20 = load u8 %t19
    %t21 = convert zext u16 u8 %t20
    %t22 = index u16 %to, 5
    store u16 %t21, %t22
    %t23 = index u8 %a, 12
    %t24 = load u8 %t23
    %t25 = convert zext u16 u8 %t24
    %t26 = index u16 %to, 6
    store u16 %t25, %t26
    %t27 = index u8 %a, 14
    %t28 = load u8 %t27
    %t29 = convert zext u16 u8 %t28
    %t30 = index u16 %to, 7
    store u16 %t29, %t30
    return void
}

function @put_together(%a : ptr, %b : ptr, %to : ptr [alias=exclusive]) -> void [no_inline=yes] {
  block ^entry:
    %t1 = load u16 %a
    %t2 = load u16 %b
    %t3 = binary mul u16 %t1, %t2
    %t4 = binary ushr u16 %t3, 8
    %t5 = convert trunc u8 u16 %t3
    %t6 = convert zext u32 u8 %t5
    %t7 = convert trunc u8 u16 %t2
    %t8 = convert zext u32 u8 %t7
    %t9 = binary shl u32 %t8, 8
    %t10 = convert trunc u8 u16 %t4
    %t11 = convert zext u32 u8 %t10
    %t12 = binary shl u32 %t11, 16
    %t13 = binary or u32 %t6, %t9
    %t14 = binary or u32 %t13, %t12
    %t15 = binary or u32 %t14, 4278190080
    store u32 %t15, %to
    %t16 = index u16 %a, 1
    %t17 = load u16 %t16
    %t18 = index u16 %b, 1
    %t19 = load u16 %t18
    %t20 = binary mul u16 %t17, %t19
    %t21 = binary ushr u16 %t20, 8
    %t22 = convert trunc u8 u16 %t20
    %t23 = convert zext u32 u8 %t22
    %t24 = convert trunc u8 u16 %t19
    %t25 = convert zext u32 u8 %t24
    %t26 = binary shl u32 %t25, 8
    %t27 = convert trunc u8 u16 %t21
    %t28 = convert zext u32 u8 %t27
    %t29 = binary shl u32 %t28, 16
    %t30 = binary or u32 %t23, %t26
    %t31 = binary or u32 %t30, %t29
    %t32 = binary or u32 %t31, 4278190080
    %t33 = index u32 %to, 1
    store u32 %t32, %t33
    %t34 = index u16 %a, 2
    %t35 = load u16 %t34
    %t36 = index u16 %b, 2
    %t37 = load u16 %t36
    %t38 = binary mul u16 %t35, %t37
    %t39 = binary ushr u16 %t38, 8
    %t40 = convert trunc u8 u16 %t38
    %t41 = convert zext u32 u8 %t40
    %t42 = convert trunc u8 u16 %t37
    %t43 = convert zext u32 u8 %t42
    %t44 = binary shl u32 %t43, 8
    %t45 = convert trunc u8 u16 %t39
    %t46 = convert zext u32 u8 %t45
    %t47 = binary shl u32 %t46, 16
    %t48 = binary or u32 %t41, %t44
    %t49 = binary or u32 %t48, %t47
    %t50 = binary or u32 %t49, 4278190080
    %t51 = index u32 %to, 2
    store u32 %t50, %t51
    %t52 = index u16 %a, 3
    %t53 = load u16 %t52
    %t54 = index u16 %b, 3
    %t55 = load u16 %t54
    %t56 = binary mul u16 %t53, %t55
    %t57 = binary ushr u16 %t56, 8
    %t58 = convert trunc u8 u16 %t56
    %t59 = convert zext u32 u8 %t58
    %t60 = convert trunc u8 u16 %t55
    %t61 = convert zext u32 u8 %t60
    %t62 = binary shl u32 %t61, 8
    %t63 = convert trunc u8 u16 %t57
    %t64 = convert zext u32 u8 %t63
    %t65 = binary shl u32 %t64, 16
    %t66 = binary or u32 %t59, %t62
    %t67 = binary or u32 %t66, %t65
    %t68 = binary or u32 %t67, 4278190080
    %t69 = index u32 %to, 3
    store u32 %t68, %t69
    %t70 = index u16 %a, 4
    %t71 = load u16 %t70
    %t72 = index u16 %b, 4
    %t73 = load u16 %t72
    %t74 = binary mul u16 %t71, %t73
    %t75 = binary ushr u16 %t74, 8
    %t76 = convert trunc u8 u16 %t74
    %t77 = convert zext u32 u8 %t76
    %t78 = convert trunc u8 u16 %t73
    %t79 = convert zext u32 u8 %t78
    %t80 = binary shl u32 %t79, 8
    %t81 = convert trunc u8 u16 %t75
    %t82 = convert zext u32 u8 %t81
    %t83 = binary shl u32 %t82, 16
    %t84 = binary or u32 %t77, %t80
    %t85 = binary or u32 %t84, %t83
    %t86 = binary or u32 %t85, 4278190080
    %t87 = index u32 %to, 4
    store u32 %t86, %t87
    %t88 = index u16 %a, 5
    %t89 = load u16 %t88
    %t90 = index u16 %b, 5
    %t91 = load u16 %t90
    %t92 = binary mul u16 %t89, %t91
    %t93 = binary ushr u16 %t92, 8
    %t94 = convert trunc u8 u16 %t92
    %t95 = convert zext u32 u8 %t94
    %t96 = convert trunc u8 u16 %t91
    %t97 = convert zext u32 u8 %t96
    %t98 = binary shl u32 %t97, 8
    %t99 = convert trunc u8 u16 %t93
    %t100 = convert zext u32 u8 %t99
    %t101 = binary shl u32 %t100, 16
    %t102 = binary or u32 %t95, %t98
    %t103 = binary or u32 %t102, %t101
    %t104 = binary or u32 %t103, 4278190080
    %t105 = index u32 %to, 5
    store u32 %t104, %t105
    %t106 = index u16 %a, 6
    %t107 = load u16 %t106
    %t108 = index u16 %b, 6
    %t109 = load u16 %t108
    %t110 = binary mul u16 %t107, %t109
    %t111 = binary ushr u16 %t110, 8
    %t112 = convert trunc u8 u16 %t110
    %t113 = convert zext u32 u8 %t112
    %t114 = convert trunc u8 u16 %t109
    %t115 = convert zext u32 u8 %t114
    %t116 = binary shl u32 %t115, 8
    %t117 = convert trunc u8 u16 %t111
    %t118 = convert zext u32 u8 %t117
    %t119 = binary shl u32 %t118, 16
    %t120 = binary or u32 %t113, %t116
    %t121 = binary or u32 %t120, %t119
    %t122 = binary or u32 %t121, 4278190080
    %t123 = index u32 %to, 6
    store u32 %t122, %t123
    %t124 = index u16 %a, 7
    %t125 = load u16 %t124
    %t126 = index u16 %b, 7
    %t127 = load u16 %t126
    %t128 = binary mul u16 %t125, %t127
    %t129 = binary ushr u16 %t128, 8
    %t130 = convert trunc u8 u16 %t128
    %t131 = convert zext u32 u8 %t130
    %t132 = convert trunc u8 u16 %t127
    %t133 = convert zext u32 u8 %t132
    %t134 = binary shl u32 %t133, 8
    %t135 = convert trunc u8 u16 %t129
    %t136 = convert zext u32 u8 %t135
    %t137 = binary shl u32 %t136, 16
    %t138 = binary or u32 %t131, %t134
    %t139 = binary or u32 %t138, %t137
    %t140 = binary or u32 %t139, 4278190080
    %t141 = index u32 %to, 7
    store u32 %t140, %t141
    return void
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = addr @a
    %b = addr @b
    %to = addr @to
    call void @take_apart(%a, %to)
    %next1 = index u8 %to, 16
    call void @every_other(%b, %next1)
    %next2 = index u8 %to, 32
    call void @put_together(%b, %a, %next2)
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
