# A view of 45 slices takes 720 bytes. Its maker writes all of them and calls
# nothing. The two callers read one or two fields, so making the view in place
# leaves an addition each. A result that goes to the caller's own caller stays
# a call: all of it is needed.
function @make_view(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=720], %base : ptr) -> void [inline_hint=yes] {
  block ^entry:
    %p0 = index inbounds u8 %base, 0
    %d0 = index inbounds u8 %out, 0
    store ptr %p0, %d0
    %n0 = index inbounds u8 %out, 8
    store i64 1, %n0
    %p1 = index inbounds u8 %base, 16
    %d1 = index inbounds u8 %out, 16
    store ptr %p1, %d1
    %n1 = index inbounds u8 %out, 24
    store i64 2, %n1
    %p2 = index inbounds u8 %base, 32
    %d2 = index inbounds u8 %out, 32
    store ptr %p2, %d2
    %n2 = index inbounds u8 %out, 40
    store i64 3, %n2
    %p3 = index inbounds u8 %base, 48
    %d3 = index inbounds u8 %out, 48
    store ptr %p3, %d3
    %n3 = index inbounds u8 %out, 56
    store i64 4, %n3
    %p4 = index inbounds u8 %base, 64
    %d4 = index inbounds u8 %out, 64
    store ptr %p4, %d4
    %n4 = index inbounds u8 %out, 72
    store i64 5, %n4
    %p5 = index inbounds u8 %base, 80
    %d5 = index inbounds u8 %out, 80
    store ptr %p5, %d5
    %n5 = index inbounds u8 %out, 88
    store i64 6, %n5
    %p6 = index inbounds u8 %base, 96
    %d6 = index inbounds u8 %out, 96
    store ptr %p6, %d6
    %n6 = index inbounds u8 %out, 104
    store i64 7, %n6
    %p7 = index inbounds u8 %base, 112
    %d7 = index inbounds u8 %out, 112
    store ptr %p7, %d7
    %n7 = index inbounds u8 %out, 120
    store i64 8, %n7
    %p8 = index inbounds u8 %base, 128
    %d8 = index inbounds u8 %out, 128
    store ptr %p8, %d8
    %n8 = index inbounds u8 %out, 136
    store i64 9, %n8
    %p9 = index inbounds u8 %base, 144
    %d9 = index inbounds u8 %out, 144
    store ptr %p9, %d9
    %n9 = index inbounds u8 %out, 152
    store i64 10, %n9
    %p10 = index inbounds u8 %base, 160
    %d10 = index inbounds u8 %out, 160
    store ptr %p10, %d10
    %n10 = index inbounds u8 %out, 168
    store i64 11, %n10
    %p11 = index inbounds u8 %base, 176
    %d11 = index inbounds u8 %out, 176
    store ptr %p11, %d11
    %n11 = index inbounds u8 %out, 184
    store i64 12, %n11
    %p12 = index inbounds u8 %base, 192
    %d12 = index inbounds u8 %out, 192
    store ptr %p12, %d12
    %n12 = index inbounds u8 %out, 200
    store i64 13, %n12
    %p13 = index inbounds u8 %base, 208
    %d13 = index inbounds u8 %out, 208
    store ptr %p13, %d13
    %n13 = index inbounds u8 %out, 216
    store i64 14, %n13
    %p14 = index inbounds u8 %base, 224
    %d14 = index inbounds u8 %out, 224
    store ptr %p14, %d14
    %n14 = index inbounds u8 %out, 232
    store i64 15, %n14
    %p15 = index inbounds u8 %base, 240
    %d15 = index inbounds u8 %out, 240
    store ptr %p15, %d15
    %n15 = index inbounds u8 %out, 248
    store i64 16, %n15
    %p16 = index inbounds u8 %base, 256
    %d16 = index inbounds u8 %out, 256
    store ptr %p16, %d16
    %n16 = index inbounds u8 %out, 264
    store i64 17, %n16
    %p17 = index inbounds u8 %base, 272
    %d17 = index inbounds u8 %out, 272
    store ptr %p17, %d17
    %n17 = index inbounds u8 %out, 280
    store i64 18, %n17
    %p18 = index inbounds u8 %base, 288
    %d18 = index inbounds u8 %out, 288
    store ptr %p18, %d18
    %n18 = index inbounds u8 %out, 296
    store i64 19, %n18
    %p19 = index inbounds u8 %base, 304
    %d19 = index inbounds u8 %out, 304
    store ptr %p19, %d19
    %n19 = index inbounds u8 %out, 312
    store i64 20, %n19
    %p20 = index inbounds u8 %base, 320
    %d20 = index inbounds u8 %out, 320
    store ptr %p20, %d20
    %n20 = index inbounds u8 %out, 328
    store i64 21, %n20
    %p21 = index inbounds u8 %base, 336
    %d21 = index inbounds u8 %out, 336
    store ptr %p21, %d21
    %n21 = index inbounds u8 %out, 344
    store i64 22, %n21
    %p22 = index inbounds u8 %base, 352
    %d22 = index inbounds u8 %out, 352
    store ptr %p22, %d22
    %n22 = index inbounds u8 %out, 360
    store i64 23, %n22
    %p23 = index inbounds u8 %base, 368
    %d23 = index inbounds u8 %out, 368
    store ptr %p23, %d23
    %n23 = index inbounds u8 %out, 376
    store i64 24, %n23
    %p24 = index inbounds u8 %base, 384
    %d24 = index inbounds u8 %out, 384
    store ptr %p24, %d24
    %n24 = index inbounds u8 %out, 392
    store i64 25, %n24
    %p25 = index inbounds u8 %base, 400
    %d25 = index inbounds u8 %out, 400
    store ptr %p25, %d25
    %n25 = index inbounds u8 %out, 408
    store i64 26, %n25
    %p26 = index inbounds u8 %base, 416
    %d26 = index inbounds u8 %out, 416
    store ptr %p26, %d26
    %n26 = index inbounds u8 %out, 424
    store i64 27, %n26
    %p27 = index inbounds u8 %base, 432
    %d27 = index inbounds u8 %out, 432
    store ptr %p27, %d27
    %n27 = index inbounds u8 %out, 440
    store i64 28, %n27
    %p28 = index inbounds u8 %base, 448
    %d28 = index inbounds u8 %out, 448
    store ptr %p28, %d28
    %n28 = index inbounds u8 %out, 456
    store i64 29, %n28
    %p29 = index inbounds u8 %base, 464
    %d29 = index inbounds u8 %out, 464
    store ptr %p29, %d29
    %n29 = index inbounds u8 %out, 472
    store i64 30, %n29
    %p30 = index inbounds u8 %base, 480
    %d30 = index inbounds u8 %out, 480
    store ptr %p30, %d30
    %n30 = index inbounds u8 %out, 488
    store i64 31, %n30
    %p31 = index inbounds u8 %base, 496
    %d31 = index inbounds u8 %out, 496
    store ptr %p31, %d31
    %n31 = index inbounds u8 %out, 504
    store i64 32, %n31
    %p32 = index inbounds u8 %base, 512
    %d32 = index inbounds u8 %out, 512
    store ptr %p32, %d32
    %n32 = index inbounds u8 %out, 520
    store i64 33, %n32
    %p33 = index inbounds u8 %base, 528
    %d33 = index inbounds u8 %out, 528
    store ptr %p33, %d33
    %n33 = index inbounds u8 %out, 536
    store i64 34, %n33
    %p34 = index inbounds u8 %base, 544
    %d34 = index inbounds u8 %out, 544
    store ptr %p34, %d34
    %n34 = index inbounds u8 %out, 552
    store i64 35, %n34
    %p35 = index inbounds u8 %base, 560
    %d35 = index inbounds u8 %out, 560
    store ptr %p35, %d35
    %n35 = index inbounds u8 %out, 568
    store i64 36, %n35
    %p36 = index inbounds u8 %base, 576
    %d36 = index inbounds u8 %out, 576
    store ptr %p36, %d36
    %n36 = index inbounds u8 %out, 584
    store i64 37, %n36
    %p37 = index inbounds u8 %base, 592
    %d37 = index inbounds u8 %out, 592
    store ptr %p37, %d37
    %n37 = index inbounds u8 %out, 600
    store i64 38, %n37
    %p38 = index inbounds u8 %base, 608
    %d38 = index inbounds u8 %out, 608
    store ptr %p38, %d38
    %n38 = index inbounds u8 %out, 616
    store i64 39, %n38
    %p39 = index inbounds u8 %base, 624
    %d39 = index inbounds u8 %out, 624
    store ptr %p39, %d39
    %n39 = index inbounds u8 %out, 632
    store i64 40, %n39
    %p40 = index inbounds u8 %base, 640
    %d40 = index inbounds u8 %out, 640
    store ptr %p40, %d40
    %n40 = index inbounds u8 %out, 648
    store i64 41, %n40
    %p41 = index inbounds u8 %base, 656
    %d41 = index inbounds u8 %out, 656
    store ptr %p41, %d41
    %n41 = index inbounds u8 %out, 664
    store i64 42, %n41
    %p42 = index inbounds u8 %base, 672
    %d42 = index inbounds u8 %out, 672
    store ptr %p42, %d42
    %n42 = index inbounds u8 %out, 680
    store i64 43, %n42
    %p43 = index inbounds u8 %base, 688
    %d43 = index inbounds u8 %out, 688
    store ptr %p43, %d43
    %n43 = index inbounds u8 %out, 696
    store i64 44, %n43
    %p44 = index inbounds u8 %base, 704
    %d44 = index inbounds u8 %out, 704
    store ptr %p44, %d44
    %n44 = index inbounds u8 %out, 712
    store i64 45, %n44
    return void
}
function @one_field(%base : ptr) -> i64 [no_inline=yes] {
  slot $view : obj<720x8>
  block ^entry:
    %v = addr $view
    call void @make_view(%v, %base)
    %f = index inbounds u8 %v, 608
    %p = load ptr %f
    %r = load i64 %p
    return i64 %r
}
function @length(%base : ptr, %which : i1) -> i64 [no_inline=yes] {
  slot $view : obj<720x8>
  block ^entry:
    %v = addr $view
    call void @make_view(%v, %base)
    %f = index inbounds u8 %v, 632
    %n = load i64 %f
    %g = index inbounds u8 %v, 712
    %m = load i64 %g
    %r = select i64 %which, %n, %m
    return i64 %r
}
function @hand_on(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=720], %base : ptr) -> void [no_inline=yes] {
  block ^entry:
    call void @make_view(%out, %base)
    return void
}
function @main() -> i32 [role=entry] {
  slot $data : obj<720x8>
  slot $view : obj<720x8>
  block ^entry:
    %d = addr $data
    zeroinit 720x8 %d
    %at = index inbounds u8 %d, 608
    store i64 77, %at
    %a = call i64 @one_field(%d)
    %b = call i64 @length(%d, 1)
    %c = call i64 @length(%d, 0)
    %v = addr $view
    call void @hand_on(%v, %d)
    %last = index inbounds u8 %v, 704
    %lp = load ptr %last
    %off = binary sub i64 %lp, %d
    %ab = binary add i64 %a, %b
    %abc = binary add i64 %ab, %c
    %sum = binary add i64 %abc, %off
    %ok = cmp eq i64 %sum, 866
    %r = select i32 %ok, 0, 1
    return i32 %r
}
