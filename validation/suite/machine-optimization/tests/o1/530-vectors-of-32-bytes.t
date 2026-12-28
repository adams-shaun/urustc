# Vectors of 32 bytes. Each kind of encoding has an operation here. All inputs
# and all results are live at once, so operands and results come from memory
# too. @halves does the same in two steps of 16 bytes with the instructions of
# AVX, and @plain without them. The exit status is 0 when all three agree.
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

global @in : obj<576x32> = {
  i64 4697254412429557760
  i64 4647714816530579456
  i64 4705135711785320448
  i64 -4517110423009624064
  i64 4635391489122238464
  i64 4618582155356798976
  i64 -4609152743636992000
  i64 4630298551262380032
  i64 -3818902591309584403
  i64 1736271329418089509
  i64 5596765429999857094
  i64 1672576148184018844
  i64 4727653709924270080
  i64 -4489525877436317696
  i64 4539628425485484032
  i64 4722024210380095488
  i64 4634221608750284800
  i64 4629788377867091968
  i64 4631037423076245504
  i64 -4587716664941871104
  i64 276714660974385318
  i64 -8699829993940032048
  i64 1098524073332020107
  i64 3508723071049566821
  i64 4708513413655429120
  i64 4654470218137468928
  i64 4634204019793854464
  i64 -4520488124877373440
  i64 4620693217682128896
  i64 -4589088855453335552
  i64 4630685579355357184
  i64 -4591191121685643264
  i64 84740076263776809
  i64 1567766003366382319
  i64 -6367785787453107657
  i64 7503743213781757724
  i64 -4495718326929457152
  i64 -4537376623474507776
  i64 4737223861271527424
  i64 4683743615705677824
  i64 -4590997607639154688
  i64 -4585412088570052608
  i64 -4586142164290895872
  i64 4626111610983809024
  i64 1990900198924841328
  i64 1988616193874893329
  i64 5366211252261074012
  i64 1232731387425099034
  i64 4726527812175790080
  i64 -4524991722349527040
  i64 -4491214725153554432
  i64 -4665729212871081984
  i64 4633148485401575424
  i64 -4596134525964124160
  i64 -4597753007080210432
  i64 -4586194940849029120
  i64 -6835350422342518770
  i64 -4085753532579299363
  i64 4976481267635116274
  i64 1607526764790062061
  i64 -4584664417431453696
  i64 4584664423913750528
  i64 -4500784876500418560
  i64 -4535124821515567104
  i64 4633078116657397760
  i64 -4586696318151294976
  i64 -4585077837035208704
  i64 -4585957446337429504
  i64 -3744292159545258964
  i64 3277582901077635974
  i64 -8129569757715455861
  i64 8253532202767878066
}
global @a : obj<1504x32> = {
  zero 1504
}
global @b : obj<1504x32> = {
  zero 1504
}
global @c : obj<1504x32> = {
  zero 1504
}

function @whole(%p : ptr, %o : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %x0_at = index i8 %p, 0
    %x0 = load v256 %x0_at
    %x1_at = index i8 %p, 32
    %x1 = load v256 %x1_at
    %x2_at = index i8 %p, 64
    %x2 = load v256 %x2_at
    %x3_at = index i8 %p, 96
    %x3 = load v256 %x3_at
    %x4_at = index i8 %p, 128
    %x4 = load v256 %x4_at
    %x5_at = index i8 %p, 160
    %x5 = load v256 %x5_at
    %x6_at = index i8 %p, 192
    %x6 = load v256 %x6_at
    %x7_at = index i8 %p, 224
    %x7 = load v256 %x7_at
    %x8_at = index i8 %p, 256
    %x8 = load v256 %x8_at
    %x9_at = index i8 %p, 288
    %x9 = load v256 %x9_at
    %x10_at = index i8 %p, 320
    %x10 = load v256 %x10_at
    %x11_at = index i8 %p, 352
    %x11 = load v256 %x11_at
    %x12_at = index i8 %p, 384
    %x12 = load v256 %x12_at
    %x13_at = index i8 %p, 416
    %x13 = load v256 %x13_at
    %x14_at = index i8 %p, 448
    %x14 = load v256 %x14_at
    %x15_at = index i8 %p, 480
    %x15 = load v256 %x15_at
    %x16_at = index i8 %p, 512
    %x16 = load v256 %x16_at
    %x17_at = index i8 %p, 544
    %x17 = load v256 %x17_at
    %l3_at = index i8 %p, 96
    %l3 = load v128 %l3_at
    %h3_at = index i8 %p, 112
    %h3 = load v128 %h3_at
    %l10_at = index i8 %p, 320
    %l10 = load v128 %l10_at
    %h10_at = index i8 %p, 336
    %h10 = load v128 %h10_at
    %r0 = vector v256 addps %x0, %x7
    %r1 = vector v256 subpd %x1, %x8
    %r2 = vector v256 andnps %x2, %x9
    %r3 = vector v256 paddb %x3, %x10
    %r4 = vector v256 psubusw %x4, %x11
    %r5 = vector v256 pmulld %x5, %x12
    %r6 = vector v256 pcmpgtq %x6, %x13
    %r7 = vector v256 packsswb %x7, %x14
    %r8 = vector v256 punpckhdq %x8, %x15
    %r9 = vector v256 pshufb %x9, %x16
    %r10 = vector v256 psignd %x10, %x17
    %r11 = vector v256 phaddw %x11, %x0
    %r12 = vector v256 sqrtpd %x12
    %r13 = vector v256 movddup %x13
    %r14 = vector v256 pabsw %x14
    %r15 = vector v256 cvtdq2ps %x15
    %r16 = vector v256 cmpps %x16, %x5, 1
    %r17 = vector v256 shufps %x17, %x6, 27
    %r18 = vector v256 shufpd %x0, %x7, 1
    %r19 = vector v256 palignr %x1, %x8, 5
    %r20 = vector v256 blendps %x2, %x9, 6
    %r21 = vector v256 blendpd %x3, %x10, 2
    %r22 = vector v256 pblendw %x4, %x11, 77
    %r23 = vector v256 dpps %x5, %x12, 241
    %r24 = vector v256 roundpd %x6, 1
    %r25 = vector v256 pshufd %x7, 57
    %r26 = vector v256 pshufhw %x8, 57
    %r27 = vector v256 psllwi %x9, 3
    %r28 = vector v256 psradi %x10, 7
    %r29 = vector v256 psrlqi %x11, 9
    %r30 = vector v256 pslldq %x12, 3
    %r31 = vector v256 blendvpd %x13, %x2, %x9
    %r32 = vector v256 pblendvb %x14, %x3, %x10
    %r33 = vector v256 fmaddps %x15, %x4, %x11
    %r34 = vector v256 fmaddpd %x16, %x5, %x12
    %r35 = vector v256 movmskps %x17
    %r36 = vector v256 movmskpd %x0
    %r37 = vector v256 pmovmskb %x1
    %r38 = vector v256 ptestz %x2, %x9
    %r39 = vector v256 ptestc %x3, %x10
    %r40 = vector pair %h3, %l10
    %r41 = vector low %x3
    %r42 = vector high %x3
    %r43 = vector vperm2i128 %x3, %x10, 32
    %r44 = vector vperm2i128 %x3, %x10, 33
    %r45 = vector vperm2i128 %x3, %x10, 49
    %r46 = vector vperm2i128 %x3, %x10, 3
    %o0 = index i8 %o, 0
    store v256 %r0, %o0
    %o1 = index i8 %o, 32
    store v256 %r1, %o1
    %o2 = index i8 %o, 64
    store v256 %r2, %o2
    %o3 = index i8 %o, 96
    store v256 %r3, %o3
    %o4 = index i8 %o, 128
    store v256 %r4, %o4
    %o5 = index i8 %o, 160
    store v256 %r5, %o5
    %o6 = index i8 %o, 192
    store v256 %r6, %o6
    %o7 = index i8 %o, 224
    store v256 %r7, %o7
    %o8 = index i8 %o, 256
    store v256 %r8, %o8
    %o9 = index i8 %o, 288
    store v256 %r9, %o9
    %o10 = index i8 %o, 320
    store v256 %r10, %o10
    %o11 = index i8 %o, 352
    store v256 %r11, %o11
    %o12 = index i8 %o, 384
    store v256 %r12, %o12
    %o13 = index i8 %o, 416
    store v256 %r13, %o13
    %o14 = index i8 %o, 448
    store v256 %r14, %o14
    %o15 = index i8 %o, 480
    store v256 %r15, %o15
    %o16 = index i8 %o, 512
    store v256 %r16, %o16
    %o17 = index i8 %o, 544
    store v256 %r17, %o17
    %o18 = index i8 %o, 576
    store v256 %r18, %o18
    %o19 = index i8 %o, 608
    store v256 %r19, %o19
    %o20 = index i8 %o, 640
    store v256 %r20, %o20
    %o21 = index i8 %o, 672
    store v256 %r21, %o21
    %o22 = index i8 %o, 704
    store v256 %r22, %o22
    %o23 = index i8 %o, 736
    store v256 %r23, %o23
    %o24 = index i8 %o, 768
    store v256 %r24, %o24
    %o25 = index i8 %o, 800
    store v256 %r25, %o25
    %o26 = index i8 %o, 832
    store v256 %r26, %o26
    %o27 = index i8 %o, 864
    store v256 %r27, %o27
    %o28 = index i8 %o, 896
    store v256 %r28, %o28
    %o29 = index i8 %o, 928
    store v256 %r29, %o29
    %o30 = index i8 %o, 960
    store v256 %r30, %o30
    %o31 = index i8 %o, 992
    store v256 %r31, %o31
    %o32 = index i8 %o, 1024
    store v256 %r32, %o32
    %o33 = index i8 %o, 1056
    store v256 %r33, %o33
    %o34 = index i8 %o, 1088
    store v256 %r34, %o34
    %o35 = index i8 %o, 1120
    store i32 %r35, %o35
    %o36 = index i8 %o, 1152
    store i32 %r36, %o36
    %o37 = index i8 %o, 1184
    store i32 %r37, %o37
    %o38 = index i8 %o, 1216
    store i32 %r38, %o38
    %o39 = index i8 %o, 1248
    store i32 %r39, %o39
    %o40 = index i8 %o, 1280
    store v256 %r40, %o40
    %o41 = index i8 %o, 1312
    store v128 %r41, %o41
    %o42 = index i8 %o, 1344
    store v128 %r42, %o42
    %o43 = index i8 %o, 1376
    store v256 %r43, %o43
    %o44 = index i8 %o, 1408
    store v256 %r44, %o44
    %o45 = index i8 %o, 1440
    store v256 %r45, %o45
    %o46 = index i8 %o, 1472
    store v256 %r46, %o46
    return void
}

function @halves(%p : ptr, %o : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %l0_at = index i8 %p, 0
    %l0 = load v128 %l0_at
    %h0_at = index i8 %p, 16
    %h0 = load v128 %h0_at
    %l1_at = index i8 %p, 32
    %l1 = load v128 %l1_at
    %h1_at = index i8 %p, 48
    %h1 = load v128 %h1_at
    %l2_at = index i8 %p, 64
    %l2 = load v128 %l2_at
    %h2_at = index i8 %p, 80
    %h2 = load v128 %h2_at
    %l3_at = index i8 %p, 96
    %l3 = load v128 %l3_at
    %h3_at = index i8 %p, 112
    %h3 = load v128 %h3_at
    %l4_at = index i8 %p, 128
    %l4 = load v128 %l4_at
    %h4_at = index i8 %p, 144
    %h4 = load v128 %h4_at
    %l5_at = index i8 %p, 160
    %l5 = load v128 %l5_at
    %h5_at = index i8 %p, 176
    %h5 = load v128 %h5_at
    %l6_at = index i8 %p, 192
    %l6 = load v128 %l6_at
    %h6_at = index i8 %p, 208
    %h6 = load v128 %h6_at
    %l7_at = index i8 %p, 224
    %l7 = load v128 %l7_at
    %h7_at = index i8 %p, 240
    %h7 = load v128 %h7_at
    %l8_at = index i8 %p, 256
    %l8 = load v128 %l8_at
    %h8_at = index i8 %p, 272
    %h8 = load v128 %h8_at
    %l9_at = index i8 %p, 288
    %l9 = load v128 %l9_at
    %h9_at = index i8 %p, 304
    %h9 = load v128 %h9_at
    %l10_at = index i8 %p, 320
    %l10 = load v128 %l10_at
    %h10_at = index i8 %p, 336
    %h10 = load v128 %h10_at
    %l11_at = index i8 %p, 352
    %l11 = load v128 %l11_at
    %h11_at = index i8 %p, 368
    %h11 = load v128 %h11_at
    %l12_at = index i8 %p, 384
    %l12 = load v128 %l12_at
    %h12_at = index i8 %p, 400
    %h12 = load v128 %h12_at
    %l13_at = index i8 %p, 416
    %l13 = load v128 %l13_at
    %h13_at = index i8 %p, 432
    %h13 = load v128 %h13_at
    %l14_at = index i8 %p, 448
    %l14 = load v128 %l14_at
    %h14_at = index i8 %p, 464
    %h14 = load v128 %h14_at
    %l15_at = index i8 %p, 480
    %l15 = load v128 %l15_at
    %h15_at = index i8 %p, 496
    %h15 = load v128 %h15_at
    %l16_at = index i8 %p, 512
    %l16 = load v128 %l16_at
    %h16_at = index i8 %p, 528
    %h16 = load v128 %h16_at
    %l17_at = index i8 %p, 544
    %l17 = load v128 %l17_at
    %h17_at = index i8 %p, 560
    %h17 = load v128 %h17_at
    %r0l = vector addps %l0, %l7
    %r0h = vector addps %h0, %h7
    %r1l = vector subpd %l1, %l8
    %r1h = vector subpd %h1, %h8
    %r2l = vector andnps %l2, %l9
    %r2h = vector andnps %h2, %h9
    %r3l = vector paddb %l3, %l10
    %r3h = vector paddb %h3, %h10
    %r4l = vector psubusw %l4, %l11
    %r4h = vector psubusw %h4, %h11
    %r5l = vector pmulld %l5, %l12
    %r5h = vector pmulld %h5, %h12
    %r6l = vector pcmpgtq %l6, %l13
    %r6h = vector pcmpgtq %h6, %h13
    %r7l = vector packsswb %l7, %l14
    %r7h = vector packsswb %h7, %h14
    %r8l = vector punpckhdq %l8, %l15
    %r8h = vector punpckhdq %h8, %h15
    %r9l = vector pshufb %l9, %l16
    %r9h = vector pshufb %h9, %h16
    %r10l = vector psignd %l10, %l17
    %r10h = vector psignd %h10, %h17
    %r11l = vector phaddw %l11, %l0
    %r11h = vector phaddw %h11, %h0
    %r12l = vector sqrtpd %l12
    %r12h = vector sqrtpd %h12
    %r13l = vector movddup %l13
    %r13h = vector movddup %h13
    %r14l = vector pabsw %l14
    %r14h = vector pabsw %h14
    %r15l = vector cvtdq2ps %l15
    %r15h = vector cvtdq2ps %h15
    %r16l = vector cmpps %l16, %l5, 1
    %r16h = vector cmpps %h16, %h5, 1
    %r17l = vector shufps %l17, %l6, 27
    %r17h = vector shufps %h17, %h6, 27
    %r18l = vector shufpd %l0, %l7, 1
    %r18h = vector shufpd %h0, %h7, 1
    %r19l = vector palignr %l1, %l8, 5
    %r19h = vector palignr %h1, %h8, 5
    %r20l = vector blendps %l2, %l9, 6
    %r20h = vector blendps %h2, %h9, 6
    %r21l = vector blendpd %l3, %l10, 2
    %r21h = vector blendpd %h3, %h10, 2
    %r22l = vector pblendw %l4, %l11, 77
    %r22h = vector pblendw %h4, %h11, 77
    %r23l = vector dpps %l5, %l12, 241
    %r23h = vector dpps %h5, %h12, 241
    %r24l = vector roundpd %l6, 1
    %r24h = vector roundpd %h6, 1
    %r25l = vector pshufd %l7, 57
    %r25h = vector pshufd %h7, 57
    %r26l = vector pshufhw %l8, 57
    %r26h = vector pshufhw %h8, 57
    %r27l = vector psllwi %l9, 3
    %r27h = vector psllwi %h9, 3
    %r28l = vector psradi %l10, 7
    %r28h = vector psradi %h10, 7
    %r29l = vector psrlqi %l11, 9
    %r29h = vector psrlqi %h11, 9
    %r30l = vector pslldq %l12, 3
    %r30h = vector pslldq %h12, 3
    %r31l = vector blendvpd %l13, %l2, %l9
    %r31h = vector blendvpd %h13, %h2, %h9
    %r32l = vector pblendvb %l14, %l3, %l10
    %r32h = vector pblendvb %h14, %h3, %h10
    %r33l = vector fmaddps %l15, %l4, %l11
    %r33h = vector fmaddps %h15, %h4, %h11
    %r34l = vector fmaddpd %l16, %l5, %l12
    %r34h = vector fmaddpd %h16, %h5, %h12
    %r35l = vector movmskps %l17
    %r35h = vector movmskps %h17
    %s35 = binary shl i32 %r35h, 4
    %r35 = binary or i32 %r35l, %s35
    %r36l = vector movmskpd %l0
    %r36h = vector movmskpd %h0
    %s36 = binary shl i32 %r36h, 2
    %r36 = binary or i32 %r36l, %s36
    %r37l = vector pmovmskb %l1
    %r37h = vector pmovmskb %h1
    %s37 = binary shl i32 %r37h, 16
    %r37 = binary or i32 %r37l, %s37
    %r38l = vector ptestz %l2, %l9
    %r38h = vector ptestz %h2, %h9
    %r38 = binary and i32 %r38l, %r38h
    %r39l = vector ptestc %l3, %l10
    %r39h = vector ptestc %h3, %h10
    %r39 = binary and i32 %r39l, %r39h
    %o0l = index i8 %o, 0
    store v128 %r0l, %o0l
    %o0h = index i8 %o, 16
    store v128 %r0h, %o0h
    %o1l = index i8 %o, 32
    store v128 %r1l, %o1l
    %o1h = index i8 %o, 48
    store v128 %r1h, %o1h
    %o2l = index i8 %o, 64
    store v128 %r2l, %o2l
    %o2h = index i8 %o, 80
    store v128 %r2h, %o2h
    %o3l = index i8 %o, 96
    store v128 %r3l, %o3l
    %o3h = index i8 %o, 112
    store v128 %r3h, %o3h
    %o4l = index i8 %o, 128
    store v128 %r4l, %o4l
    %o4h = index i8 %o, 144
    store v128 %r4h, %o4h
    %o5l = index i8 %o, 160
    store v128 %r5l, %o5l
    %o5h = index i8 %o, 176
    store v128 %r5h, %o5h
    %o6l = index i8 %o, 192
    store v128 %r6l, %o6l
    %o6h = index i8 %o, 208
    store v128 %r6h, %o6h
    %o7l = index i8 %o, 224
    store v128 %r7l, %o7l
    %o7h = index i8 %o, 240
    store v128 %r7h, %o7h
    %o8l = index i8 %o, 256
    store v128 %r8l, %o8l
    %o8h = index i8 %o, 272
    store v128 %r8h, %o8h
    %o9l = index i8 %o, 288
    store v128 %r9l, %o9l
    %o9h = index i8 %o, 304
    store v128 %r9h, %o9h
    %o10l = index i8 %o, 320
    store v128 %r10l, %o10l
    %o10h = index i8 %o, 336
    store v128 %r10h, %o10h
    %o11l = index i8 %o, 352
    store v128 %r11l, %o11l
    %o11h = index i8 %o, 368
    store v128 %r11h, %o11h
    %o12l = index i8 %o, 384
    store v128 %r12l, %o12l
    %o12h = index i8 %o, 400
    store v128 %r12h, %o12h
    %o13l = index i8 %o, 416
    store v128 %r13l, %o13l
    %o13h = index i8 %o, 432
    store v128 %r13h, %o13h
    %o14l = index i8 %o, 448
    store v128 %r14l, %o14l
    %o14h = index i8 %o, 464
    store v128 %r14h, %o14h
    %o15l = index i8 %o, 480
    store v128 %r15l, %o15l
    %o15h = index i8 %o, 496
    store v128 %r15h, %o15h
    %o16l = index i8 %o, 512
    store v128 %r16l, %o16l
    %o16h = index i8 %o, 528
    store v128 %r16h, %o16h
    %o17l = index i8 %o, 544
    store v128 %r17l, %o17l
    %o17h = index i8 %o, 560
    store v128 %r17h, %o17h
    %o18l = index i8 %o, 576
    store v128 %r18l, %o18l
    %o18h = index i8 %o, 592
    store v128 %r18h, %o18h
    %o19l = index i8 %o, 608
    store v128 %r19l, %o19l
    %o19h = index i8 %o, 624
    store v128 %r19h, %o19h
    %o20l = index i8 %o, 640
    store v128 %r20l, %o20l
    %o20h = index i8 %o, 656
    store v128 %r20h, %o20h
    %o21l = index i8 %o, 672
    store v128 %r21l, %o21l
    %o21h = index i8 %o, 688
    store v128 %r21h, %o21h
    %o22l = index i8 %o, 704
    store v128 %r22l, %o22l
    %o22h = index i8 %o, 720
    store v128 %r22h, %o22h
    %o23l = index i8 %o, 736
    store v128 %r23l, %o23l
    %o23h = index i8 %o, 752
    store v128 %r23h, %o23h
    %o24l = index i8 %o, 768
    store v128 %r24l, %o24l
    %o24h = index i8 %o, 784
    store v128 %r24h, %o24h
    %o25l = index i8 %o, 800
    store v128 %r25l, %o25l
    %o25h = index i8 %o, 816
    store v128 %r25h, %o25h
    %o26l = index i8 %o, 832
    store v128 %r26l, %o26l
    %o26h = index i8 %o, 848
    store v128 %r26h, %o26h
    %o27l = index i8 %o, 864
    store v128 %r27l, %o27l
    %o27h = index i8 %o, 880
    store v128 %r27h, %o27h
    %o28l = index i8 %o, 896
    store v128 %r28l, %o28l
    %o28h = index i8 %o, 912
    store v128 %r28h, %o28h
    %o29l = index i8 %o, 928
    store v128 %r29l, %o29l
    %o29h = index i8 %o, 944
    store v128 %r29h, %o29h
    %o30l = index i8 %o, 960
    store v128 %r30l, %o30l
    %o30h = index i8 %o, 976
    store v128 %r30h, %o30h
    %o31l = index i8 %o, 992
    store v128 %r31l, %o31l
    %o31h = index i8 %o, 1008
    store v128 %r31h, %o31h
    %o32l = index i8 %o, 1024
    store v128 %r32l, %o32l
    %o32h = index i8 %o, 1040
    store v128 %r32h, %o32h
    %o33l = index i8 %o, 1056
    store v128 %r33l, %o33l
    %o33h = index i8 %o, 1072
    store v128 %r33h, %o33h
    %o34l = index i8 %o, 1088
    store v128 %r34l, %o34l
    %o34h = index i8 %o, 1104
    store v128 %r34h, %o34h
    %o35 = index i8 %o, 1120
    store i32 %r35, %o35
    %o36 = index i8 %o, 1152
    store i32 %r36, %o36
    %o37 = index i8 %o, 1184
    store i32 %r37, %o37
    %o38 = index i8 %o, 1216
    store i32 %r38, %o38
    %o39 = index i8 %o, 1248
    store i32 %r39, %o39
    %o40l = index i8 %o, 1280
    store v128 %h3, %o40l
    %o40h = index i8 %o, 1296
    store v128 %l10, %o40h
    %o41l = index i8 %o, 1312
    store v128 %l3, %o41l
    %o42l = index i8 %o, 1344
    store v128 %h3, %o42l
    %o43l = index i8 %o, 1376
    store v128 %l3, %o43l
    %o43h = index i8 %o, 1392
    store v128 %l10, %o43h
    %o44l = index i8 %o, 1408
    store v128 %h3, %o44l
    %o44h = index i8 %o, 1424
    store v128 %l10, %o44h
    %o45l = index i8 %o, 1440
    store v128 %h3, %o45l
    %o45h = index i8 %o, 1456
    store v128 %h10, %o45h
    %o46l = index i8 %o, 1472
    store v128 %h10, %o46l
    %o46h = index i8 %o, 1488
    store v128 %l3, %o46h
    return void
}

function @plain(%p : ptr, %o : ptr) -> void [no_inline=yes] {
  block ^entry:
    %l0_at = index i8 %p, 0
    %l0 = load v128 %l0_at
    %h0_at = index i8 %p, 16
    %h0 = load v128 %h0_at
    %l1_at = index i8 %p, 32
    %l1 = load v128 %l1_at
    %h1_at = index i8 %p, 48
    %h1 = load v128 %h1_at
    %l2_at = index i8 %p, 64
    %l2 = load v128 %l2_at
    %h2_at = index i8 %p, 80
    %h2 = load v128 %h2_at
    %l3_at = index i8 %p, 96
    %l3 = load v128 %l3_at
    %h3_at = index i8 %p, 112
    %h3 = load v128 %h3_at
    %l4_at = index i8 %p, 128
    %l4 = load v128 %l4_at
    %h4_at = index i8 %p, 144
    %h4 = load v128 %h4_at
    %l5_at = index i8 %p, 160
    %l5 = load v128 %l5_at
    %h5_at = index i8 %p, 176
    %h5 = load v128 %h5_at
    %l6_at = index i8 %p, 192
    %l6 = load v128 %l6_at
    %h6_at = index i8 %p, 208
    %h6 = load v128 %h6_at
    %l7_at = index i8 %p, 224
    %l7 = load v128 %l7_at
    %h7_at = index i8 %p, 240
    %h7 = load v128 %h7_at
    %l8_at = index i8 %p, 256
    %l8 = load v128 %l8_at
    %h8_at = index i8 %p, 272
    %h8 = load v128 %h8_at
    %l9_at = index i8 %p, 288
    %l9 = load v128 %l9_at
    %h9_at = index i8 %p, 304
    %h9 = load v128 %h9_at
    %l10_at = index i8 %p, 320
    %l10 = load v128 %l10_at
    %h10_at = index i8 %p, 336
    %h10 = load v128 %h10_at
    %l11_at = index i8 %p, 352
    %l11 = load v128 %l11_at
    %h11_at = index i8 %p, 368
    %h11 = load v128 %h11_at
    %l12_at = index i8 %p, 384
    %l12 = load v128 %l12_at
    %h12_at = index i8 %p, 400
    %h12 = load v128 %h12_at
    %l13_at = index i8 %p, 416
    %l13 = load v128 %l13_at
    %h13_at = index i8 %p, 432
    %h13 = load v128 %h13_at
    %l14_at = index i8 %p, 448
    %l14 = load v128 %l14_at
    %h14_at = index i8 %p, 464
    %h14 = load v128 %h14_at
    %l15_at = index i8 %p, 480
    %l15 = load v128 %l15_at
    %h15_at = index i8 %p, 496
    %h15 = load v128 %h15_at
    %l16_at = index i8 %p, 512
    %l16 = load v128 %l16_at
    %h16_at = index i8 %p, 528
    %h16 = load v128 %h16_at
    %l17_at = index i8 %p, 544
    %l17 = load v128 %l17_at
    %h17_at = index i8 %p, 560
    %h17 = load v128 %h17_at
    %r0l = vector addps %l0, %l7
    %r0h = vector addps %h0, %h7
    %r1l = vector subpd %l1, %l8
    %r1h = vector subpd %h1, %h8
    %r2l = vector andnps %l2, %l9
    %r2h = vector andnps %h2, %h9
    %r3l = vector paddb %l3, %l10
    %r3h = vector paddb %h3, %h10
    %r4l = vector psubusw %l4, %l11
    %r4h = vector psubusw %h4, %h11
    %r5l = vector pmulld %l5, %l12
    %r5h = vector pmulld %h5, %h12
    %r6l = vector pcmpgtq %l6, %l13
    %r6h = vector pcmpgtq %h6, %h13
    %r7l = vector packsswb %l7, %l14
    %r7h = vector packsswb %h7, %h14
    %r8l = vector punpckhdq %l8, %l15
    %r8h = vector punpckhdq %h8, %h15
    %r9l = vector pshufb %l9, %l16
    %r9h = vector pshufb %h9, %h16
    %r10l = vector psignd %l10, %l17
    %r10h = vector psignd %h10, %h17
    %r11l = vector phaddw %l11, %l0
    %r11h = vector phaddw %h11, %h0
    %r12l = vector sqrtpd %l12
    %r12h = vector sqrtpd %h12
    %r13l = vector movddup %l13
    %r13h = vector movddup %h13
    %r14l = vector pabsw %l14
    %r14h = vector pabsw %h14
    %r15l = vector cvtdq2ps %l15
    %r15h = vector cvtdq2ps %h15
    %r16l = vector cmpps %l16, %l5, 1
    %r16h = vector cmpps %h16, %h5, 1
    %r17l = vector shufps %l17, %l6, 27
    %r17h = vector shufps %h17, %h6, 27
    %r18l = vector shufpd %l0, %l7, 1
    %r18h = vector shufpd %h0, %h7, 1
    %r19l = vector palignr %l1, %l8, 5
    %r19h = vector palignr %h1, %h8, 5
    %r20l = vector blendps %l2, %l9, 6
    %r20h = vector blendps %h2, %h9, 6
    %r21l = vector blendpd %l3, %l10, 2
    %r21h = vector blendpd %h3, %h10, 2
    %r22l = vector pblendw %l4, %l11, 77
    %r22h = vector pblendw %h4, %h11, 77
    %r23l = vector dpps %l5, %l12, 241
    %r23h = vector dpps %h5, %h12, 241
    %r24l = vector roundpd %l6, 1
    %r24h = vector roundpd %h6, 1
    %r25l = vector pshufd %l7, 57
    %r25h = vector pshufd %h7, 57
    %r26l = vector pshufhw %l8, 57
    %r26h = vector pshufhw %h8, 57
    %r27l = vector psllwi %l9, 3
    %r27h = vector psllwi %h9, 3
    %r28l = vector psradi %l10, 7
    %r28h = vector psradi %h10, 7
    %r29l = vector psrlqi %l11, 9
    %r29h = vector psrlqi %h11, 9
    %r30l = vector pslldq %l12, 3
    %r30h = vector pslldq %h12, 3
    %r31l = vector blendvpd %l13, %l2, %l9
    %r31h = vector blendvpd %h13, %h2, %h9
    %r32l = vector pblendvb %l14, %l3, %l10
    %r32h = vector pblendvb %h14, %h3, %h10
    %r33l = vector fmaddps %l15, %l4, %l11
    %r33h = vector fmaddps %h15, %h4, %h11
    %r34l = vector fmaddpd %l16, %l5, %l12
    %r34h = vector fmaddpd %h16, %h5, %h12
    %r35l = vector movmskps %l17
    %r35h = vector movmskps %h17
    %s35 = binary shl i32 %r35h, 4
    %r35 = binary or i32 %r35l, %s35
    %r36l = vector movmskpd %l0
    %r36h = vector movmskpd %h0
    %s36 = binary shl i32 %r36h, 2
    %r36 = binary or i32 %r36l, %s36
    %r37l = vector pmovmskb %l1
    %r37h = vector pmovmskb %h1
    %s37 = binary shl i32 %r37h, 16
    %r37 = binary or i32 %r37l, %s37
    %r38l = vector ptestz %l2, %l9
    %r38h = vector ptestz %h2, %h9
    %r38 = binary and i32 %r38l, %r38h
    %r39l = vector ptestc %l3, %l10
    %r39h = vector ptestc %h3, %h10
    %r39 = binary and i32 %r39l, %r39h
    %o0l = index i8 %o, 0
    store v128 %r0l, %o0l
    %o0h = index i8 %o, 16
    store v128 %r0h, %o0h
    %o1l = index i8 %o, 32
    store v128 %r1l, %o1l
    %o1h = index i8 %o, 48
    store v128 %r1h, %o1h
    %o2l = index i8 %o, 64
    store v128 %r2l, %o2l
    %o2h = index i8 %o, 80
    store v128 %r2h, %o2h
    %o3l = index i8 %o, 96
    store v128 %r3l, %o3l
    %o3h = index i8 %o, 112
    store v128 %r3h, %o3h
    %o4l = index i8 %o, 128
    store v128 %r4l, %o4l
    %o4h = index i8 %o, 144
    store v128 %r4h, %o4h
    %o5l = index i8 %o, 160
    store v128 %r5l, %o5l
    %o5h = index i8 %o, 176
    store v128 %r5h, %o5h
    %o6l = index i8 %o, 192
    store v128 %r6l, %o6l
    %o6h = index i8 %o, 208
    store v128 %r6h, %o6h
    %o7l = index i8 %o, 224
    store v128 %r7l, %o7l
    %o7h = index i8 %o, 240
    store v128 %r7h, %o7h
    %o8l = index i8 %o, 256
    store v128 %r8l, %o8l
    %o8h = index i8 %o, 272
    store v128 %r8h, %o8h
    %o9l = index i8 %o, 288
    store v128 %r9l, %o9l
    %o9h = index i8 %o, 304
    store v128 %r9h, %o9h
    %o10l = index i8 %o, 320
    store v128 %r10l, %o10l
    %o10h = index i8 %o, 336
    store v128 %r10h, %o10h
    %o11l = index i8 %o, 352
    store v128 %r11l, %o11l
    %o11h = index i8 %o, 368
    store v128 %r11h, %o11h
    %o12l = index i8 %o, 384
    store v128 %r12l, %o12l
    %o12h = index i8 %o, 400
    store v128 %r12h, %o12h
    %o13l = index i8 %o, 416
    store v128 %r13l, %o13l
    %o13h = index i8 %o, 432
    store v128 %r13h, %o13h
    %o14l = index i8 %o, 448
    store v128 %r14l, %o14l
    %o14h = index i8 %o, 464
    store v128 %r14h, %o14h
    %o15l = index i8 %o, 480
    store v128 %r15l, %o15l
    %o15h = index i8 %o, 496
    store v128 %r15h, %o15h
    %o16l = index i8 %o, 512
    store v128 %r16l, %o16l
    %o16h = index i8 %o, 528
    store v128 %r16h, %o16h
    %o17l = index i8 %o, 544
    store v128 %r17l, %o17l
    %o17h = index i8 %o, 560
    store v128 %r17h, %o17h
    %o18l = index i8 %o, 576
    store v128 %r18l, %o18l
    %o18h = index i8 %o, 592
    store v128 %r18h, %o18h
    %o19l = index i8 %o, 608
    store v128 %r19l, %o19l
    %o19h = index i8 %o, 624
    store v128 %r19h, %o19h
    %o20l = index i8 %o, 640
    store v128 %r20l, %o20l
    %o20h = index i8 %o, 656
    store v128 %r20h, %o20h
    %o21l = index i8 %o, 672
    store v128 %r21l, %o21l
    %o21h = index i8 %o, 688
    store v128 %r21h, %o21h
    %o22l = index i8 %o, 704
    store v128 %r22l, %o22l
    %o22h = index i8 %o, 720
    store v128 %r22h, %o22h
    %o23l = index i8 %o, 736
    store v128 %r23l, %o23l
    %o23h = index i8 %o, 752
    store v128 %r23h, %o23h
    %o24l = index i8 %o, 768
    store v128 %r24l, %o24l
    %o24h = index i8 %o, 784
    store v128 %r24h, %o24h
    %o25l = index i8 %o, 800
    store v128 %r25l, %o25l
    %o25h = index i8 %o, 816
    store v128 %r25h, %o25h
    %o26l = index i8 %o, 832
    store v128 %r26l, %o26l
    %o26h = index i8 %o, 848
    store v128 %r26h, %o26h
    %o27l = index i8 %o, 864
    store v128 %r27l, %o27l
    %o27h = index i8 %o, 880
    store v128 %r27h, %o27h
    %o28l = index i8 %o, 896
    store v128 %r28l, %o28l
    %o28h = index i8 %o, 912
    store v128 %r28h, %o28h
    %o29l = index i8 %o, 928
    store v128 %r29l, %o29l
    %o29h = index i8 %o, 944
    store v128 %r29h, %o29h
    %o30l = index i8 %o, 960
    store v128 %r30l, %o30l
    %o30h = index i8 %o, 976
    store v128 %r30h, %o30h
    %o31l = index i8 %o, 992
    store v128 %r31l, %o31l
    %o31h = index i8 %o, 1008
    store v128 %r31h, %o31h
    %o32l = index i8 %o, 1024
    store v128 %r32l, %o32l
    %o32h = index i8 %o, 1040
    store v128 %r32h, %o32h
    %o33l = index i8 %o, 1056
    store v128 %r33l, %o33l
    %o33h = index i8 %o, 1072
    store v128 %r33h, %o33h
    %o34l = index i8 %o, 1088
    store v128 %r34l, %o34l
    %o34h = index i8 %o, 1104
    store v128 %r34h, %o34h
    %o35 = index i8 %o, 1120
    store i32 %r35, %o35
    %o36 = index i8 %o, 1152
    store i32 %r36, %o36
    %o37 = index i8 %o, 1184
    store i32 %r37, %o37
    %o38 = index i8 %o, 1216
    store i32 %r38, %o38
    %o39 = index i8 %o, 1248
    store i32 %r39, %o39
    %o40l = index i8 %o, 1280
    store v128 %h3, %o40l
    %o40h = index i8 %o, 1296
    store v128 %l10, %o40h
    %o41l = index i8 %o, 1312
    store v128 %l3, %o41l
    %o42l = index i8 %o, 1344
    store v128 %h3, %o42l
    %o43l = index i8 %o, 1376
    store v128 %l3, %o43l
    %o43h = index i8 %o, 1392
    store v128 %l10, %o43h
    %o44l = index i8 %o, 1408
    store v128 %h3, %o44l
    %o44h = index i8 %o, 1424
    store v128 %l10, %o44h
    %o45l = index i8 %o, 1440
    store v128 %h3, %o45l
    %o45h = index i8 %o, 1456
    store v128 %h10, %o45h
    %o46l = index i8 %o, 1472
    store v128 %h10, %o46l
    %o46h = index i8 %o, 1488
    store v128 %l3, %o46h
    return void
}

function @differ(%x : ptr, %y : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %any = phi i64 [^entry: 0, ^loop: %more]
    %px = index i64 %x, %i
    %py = index i64 %y, %i
    %a = load i64 %px
    %b = load i64 %py
    %d = binary xor i64 %a, %b
    %more = binary or i64 %any, %d
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, 188
    branch %again, ^loop, ^done
  block ^done:
    return i64 %more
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

function @main() -> i32 {
  block ^entry:
    %ready = call i1 @has_avx2()
    branch %ready, ^run, ^good
  block ^run:
    call void @whole(@in, @a)
    call void @halves(@in, @b)
    call void @plain(@in, @c)
    %first = call i64 @differ(@a, @b)
    %second = call i64 @differ(@a, @c)
    %any = binary or i64 %first, %second
    %same = cmp eq i64 %any, 0
    branch %same, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
