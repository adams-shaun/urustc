# `rebuild` is long and called once, but by a function that has to go into each
# of its three callers. Moving it there first makes three copies of it.

function @rebuild(%x : i64) -> i64 [binding=internal] {
  block ^entry:
    %ma0 = binary mul i64 %x, 2654435761
    %mb0 = binary ushr i64 %ma0, 13
    %mc0 = binary xor i64 %ma0, %mb0
    %md0 = binary add i64 %mc0, %x
    %ma1 = binary mul i64 %md0, 2654435763
    %mb1 = binary ushr i64 %ma1, 14
    %mc1 = binary xor i64 %ma1, %mb1
    %md1 = binary add i64 %mc1, %md0
    %ma2 = binary mul i64 %md1, 2654435765
    %mb2 = binary ushr i64 %ma2, 15
    %mc2 = binary xor i64 %ma2, %mb2
    %md2 = binary add i64 %mc2, %md1
    %ma3 = binary mul i64 %md2, 2654435767
    %mb3 = binary ushr i64 %ma3, 16
    %mc3 = binary xor i64 %ma3, %mb3
    %md3 = binary add i64 %mc3, %md2
    %ma4 = binary mul i64 %md3, 2654435769
    %mb4 = binary ushr i64 %ma4, 17
    %mc4 = binary xor i64 %ma4, %mb4
    %md4 = binary add i64 %mc4, %md3
    %ma5 = binary mul i64 %md4, 2654435771
    %mb5 = binary ushr i64 %ma5, 18
    %mc5 = binary xor i64 %ma5, %mb5
    %md5 = binary add i64 %mc5, %md4
    %ma6 = binary mul i64 %md5, 2654435773
    %mb6 = binary ushr i64 %ma6, 19
    %mc6 = binary xor i64 %ma6, %mb6
    %md6 = binary add i64 %mc6, %md5
    %ma7 = binary mul i64 %md6, 2654435775
    %mb7 = binary ushr i64 %ma7, 13
    %mc7 = binary xor i64 %ma7, %mb7
    %md7 = binary add i64 %mc7, %md6
    %ma8 = binary mul i64 %md7, 2654435777
    %mb8 = binary ushr i64 %ma8, 14
    %mc8 = binary xor i64 %ma8, %mb8
    %md8 = binary add i64 %mc8, %md7
    %ma9 = binary mul i64 %md8, 2654435779
    %mb9 = binary ushr i64 %ma9, 15
    %mc9 = binary xor i64 %ma9, %mb9
    %md9 = binary add i64 %mc9, %md8
    %ma10 = binary mul i64 %md9, 2654435781
    %mb10 = binary ushr i64 %ma10, 16
    %mc10 = binary xor i64 %ma10, %mb10
    %md10 = binary add i64 %mc10, %md9
    %ma11 = binary mul i64 %md10, 2654435783
    %mb11 = binary ushr i64 %ma11, 17
    %mc11 = binary xor i64 %ma11, %mb11
    %md11 = binary add i64 %mc11, %md10
    %ma12 = binary mul i64 %md11, 2654435785
    %mb12 = binary ushr i64 %ma12, 18
    %mc12 = binary xor i64 %ma12, %mb12
    %md12 = binary add i64 %mc12, %md11
    %ma13 = binary mul i64 %md12, 2654435787
    %mb13 = binary ushr i64 %ma13, 19
    %mc13 = binary xor i64 %ma13, %mb13
    %md13 = binary add i64 %mc13, %md12
    %ma14 = binary mul i64 %md13, 2654435789
    %mb14 = binary ushr i64 %ma14, 13
    %mc14 = binary xor i64 %ma14, %mb14
    %md14 = binary add i64 %mc14, %md13
    %ma15 = binary mul i64 %md14, 2654435791
    %mb15 = binary ushr i64 %ma15, 14
    %mc15 = binary xor i64 %ma15, %mb15
    %md15 = binary add i64 %mc15, %md14
    %ma16 = binary mul i64 %md15, 2654435793
    %mb16 = binary ushr i64 %ma16, 15
    %mc16 = binary xor i64 %ma16, %mb16
    %md16 = binary add i64 %mc16, %md15
    %ma17 = binary mul i64 %md16, 2654435795
    %mb17 = binary ushr i64 %ma17, 16
    %mc17 = binary xor i64 %ma17, %mb17
    %md17 = binary add i64 %mc17, %md16
    %ma18 = binary mul i64 %md17, 2654435797
    %mb18 = binary ushr i64 %ma18, 17
    %mc18 = binary xor i64 %ma18, %mb18
    %md18 = binary add i64 %mc18, %md17
    %ma19 = binary mul i64 %md18, 2654435799
    %mb19 = binary ushr i64 %ma19, 18
    %mc19 = binary xor i64 %ma19, %mb19
    %md19 = binary add i64 %mc19, %md18
    %ma20 = binary mul i64 %md19, 2654435801
    %mb20 = binary ushr i64 %ma20, 19
    %mc20 = binary xor i64 %ma20, %mb20
    %md20 = binary add i64 %mc20, %md19
    %ma21 = binary mul i64 %md20, 2654435803
    %mb21 = binary ushr i64 %ma21, 13
    %mc21 = binary xor i64 %ma21, %mb21
    %md21 = binary add i64 %mc21, %md20
    %ma22 = binary mul i64 %md21, 2654435805
    %mb22 = binary ushr i64 %ma22, 14
    %mc22 = binary xor i64 %ma22, %mb22
    %md22 = binary add i64 %mc22, %md21
    %ma23 = binary mul i64 %md22, 2654435807
    %mb23 = binary ushr i64 %ma23, 15
    %mc23 = binary xor i64 %ma23, %mb23
    %md23 = binary add i64 %mc23, %md22
    %ma24 = binary mul i64 %md23, 2654435809
    %mb24 = binary ushr i64 %ma24, 16
    %mc24 = binary xor i64 %ma24, %mb24
    %md24 = binary add i64 %mc24, %md23
    %ma25 = binary mul i64 %md24, 2654435811
    %mb25 = binary ushr i64 %ma25, 17
    %mc25 = binary xor i64 %ma25, %mb25
    %md25 = binary add i64 %mc25, %md24
    %ma26 = binary mul i64 %md25, 2654435813
    %mb26 = binary ushr i64 %ma26, 18
    %mc26 = binary xor i64 %ma26, %mb26
    %md26 = binary add i64 %mc26, %md25
    %ma27 = binary mul i64 %md26, 2654435815
    %mb27 = binary ushr i64 %ma27, 19
    %mc27 = binary xor i64 %ma27, %mb27
    %md27 = binary add i64 %mc27, %md26
    %ma28 = binary mul i64 %md27, 2654435817
    %mb28 = binary ushr i64 %ma28, 13
    %mc28 = binary xor i64 %ma28, %mb28
    %md28 = binary add i64 %mc28, %md27
    %ma29 = binary mul i64 %md28, 2654435819
    %mb29 = binary ushr i64 %ma29, 14
    %mc29 = binary xor i64 %ma29, %mb29
    %md29 = binary add i64 %mc29, %md28
    return i64 %md29
}

function @make_room(%x : i64) -> i64 [binding=internal, force_inline=yes] {
  block ^entry:
    %full = binary and i64 %x, 7
    %is = cmp eq i64 %full, 7
    branch %is, ^grow, ^done
  block ^grow:
    %new = call i64 @rebuild(%x)
    return i64 %new
  block ^done:
    return i64 %x
}

function @first(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @make_room(%x)
    %s = binary add i64 %r, 1
    return i64 %s
}

function @second(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @make_room(%x)
    %s = binary mul i64 %r, 3
    return i64 %s
}

function @third(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @make_room(%x)
    %s = binary xor i64 %r, 5
    return i64 %s
}

# Here the function in between has one caller as well, so nothing is copied.
function @prepare(%x : i64) -> i64 [binding=internal] {
  block ^entry:
    %na0 = binary mul i64 %x, 2654435961
    %nb0 = binary ushr i64 %na0, 13
    %nc0 = binary xor i64 %na0, %nb0
    %nd0 = binary add i64 %nc0, %x
    %na1 = binary mul i64 %nd0, 2654435963
    %nb1 = binary ushr i64 %na1, 14
    %nc1 = binary xor i64 %na1, %nb1
    %nd1 = binary add i64 %nc1, %nd0
    %na2 = binary mul i64 %nd1, 2654435965
    %nb2 = binary ushr i64 %na2, 15
    %nc2 = binary xor i64 %na2, %nb2
    %nd2 = binary add i64 %nc2, %nd1
    %na3 = binary mul i64 %nd2, 2654435967
    %nb3 = binary ushr i64 %na3, 16
    %nc3 = binary xor i64 %na3, %nb3
    %nd3 = binary add i64 %nc3, %nd2
    %na4 = binary mul i64 %nd3, 2654435969
    %nb4 = binary ushr i64 %na4, 17
    %nc4 = binary xor i64 %na4, %nb4
    %nd4 = binary add i64 %nc4, %nd3
    %na5 = binary mul i64 %nd4, 2654435971
    %nb5 = binary ushr i64 %na5, 18
    %nc5 = binary xor i64 %na5, %nb5
    %nd5 = binary add i64 %nc5, %nd4
    %na6 = binary mul i64 %nd5, 2654435973
    %nb6 = binary ushr i64 %na6, 19
    %nc6 = binary xor i64 %na6, %nb6
    %nd6 = binary add i64 %nc6, %nd5
    %na7 = binary mul i64 %nd6, 2654435975
    %nb7 = binary ushr i64 %na7, 13
    %nc7 = binary xor i64 %na7, %nb7
    %nd7 = binary add i64 %nc7, %nd6
    %na8 = binary mul i64 %nd7, 2654435977
    %nb8 = binary ushr i64 %na8, 14
    %nc8 = binary xor i64 %na8, %nb8
    %nd8 = binary add i64 %nc8, %nd7
    %na9 = binary mul i64 %nd8, 2654435979
    %nb9 = binary ushr i64 %na9, 15
    %nc9 = binary xor i64 %na9, %nb9
    %nd9 = binary add i64 %nc9, %nd8
    %na10 = binary mul i64 %nd9, 2654435981
    %nb10 = binary ushr i64 %na10, 16
    %nc10 = binary xor i64 %na10, %nb10
    %nd10 = binary add i64 %nc10, %nd9
    %na11 = binary mul i64 %nd10, 2654435983
    %nb11 = binary ushr i64 %na11, 17
    %nc11 = binary xor i64 %na11, %nb11
    %nd11 = binary add i64 %nc11, %nd10
    %na12 = binary mul i64 %nd11, 2654435985
    %nb12 = binary ushr i64 %na12, 18
    %nc12 = binary xor i64 %na12, %nb12
    %nd12 = binary add i64 %nc12, %nd11
    %na13 = binary mul i64 %nd12, 2654435987
    %nb13 = binary ushr i64 %na13, 19
    %nc13 = binary xor i64 %na13, %nb13
    %nd13 = binary add i64 %nc13, %nd12
    %na14 = binary mul i64 %nd13, 2654435989
    %nb14 = binary ushr i64 %na14, 13
    %nc14 = binary xor i64 %na14, %nb14
    %nd14 = binary add i64 %nc14, %nd13
    %na15 = binary mul i64 %nd14, 2654435991
    %nb15 = binary ushr i64 %na15, 14
    %nc15 = binary xor i64 %na15, %nb15
    %nd15 = binary add i64 %nc15, %nd14
    %na16 = binary mul i64 %nd15, 2654435993
    %nb16 = binary ushr i64 %na16, 15
    %nc16 = binary xor i64 %na16, %nb16
    %nd16 = binary add i64 %nc16, %nd15
    %na17 = binary mul i64 %nd16, 2654435995
    %nb17 = binary ushr i64 %na17, 16
    %nc17 = binary xor i64 %na17, %nb17
    %nd17 = binary add i64 %nc17, %nd16
    %na18 = binary mul i64 %nd17, 2654435997
    %nb18 = binary ushr i64 %na18, 17
    %nc18 = binary xor i64 %na18, %nb18
    %nd18 = binary add i64 %nc18, %nd17
    %na19 = binary mul i64 %nd18, 2654435999
    %nb19 = binary ushr i64 %na19, 18
    %nc19 = binary xor i64 %na19, %nb19
    %nd19 = binary add i64 %nc19, %nd18
    %na20 = binary mul i64 %nd19, 2654436001
    %nb20 = binary ushr i64 %na20, 19
    %nc20 = binary xor i64 %na20, %nb20
    %nd20 = binary add i64 %nc20, %nd19
    %na21 = binary mul i64 %nd20, 2654436003
    %nb21 = binary ushr i64 %na21, 13
    %nc21 = binary xor i64 %na21, %nb21
    %nd21 = binary add i64 %nc21, %nd20
    %na22 = binary mul i64 %nd21, 2654436005
    %nb22 = binary ushr i64 %na22, 14
    %nc22 = binary xor i64 %na22, %nb22
    %nd22 = binary add i64 %nc22, %nd21
    %na23 = binary mul i64 %nd22, 2654436007
    %nb23 = binary ushr i64 %na23, 15
    %nc23 = binary xor i64 %na23, %nb23
    %nd23 = binary add i64 %nc23, %nd22
    %na24 = binary mul i64 %nd23, 2654436009
    %nb24 = binary ushr i64 %na24, 16
    %nc24 = binary xor i64 %na24, %nb24
    %nd24 = binary add i64 %nc24, %nd23
    %na25 = binary mul i64 %nd24, 2654436011
    %nb25 = binary ushr i64 %na25, 17
    %nc25 = binary xor i64 %na25, %nb25
    %nd25 = binary add i64 %nc25, %nd24
    %na26 = binary mul i64 %nd25, 2654436013
    %nb26 = binary ushr i64 %na26, 18
    %nc26 = binary xor i64 %na26, %nb26
    %nd26 = binary add i64 %nc26, %nd25
    %na27 = binary mul i64 %nd26, 2654436015
    %nb27 = binary ushr i64 %na27, 19
    %nc27 = binary xor i64 %na27, %nb27
    %nd27 = binary add i64 %nc27, %nd26
    %na28 = binary mul i64 %nd27, 2654436017
    %nb28 = binary ushr i64 %na28, 13
    %nc28 = binary xor i64 %na28, %nb28
    %nd28 = binary add i64 %nc28, %nd27
    %na29 = binary mul i64 %nd28, 2654436019
    %nb29 = binary ushr i64 %na29, 14
    %nc29 = binary xor i64 %na29, %nb29
    %nd29 = binary add i64 %nc29, %nd28
    return i64 %nd29
}

function @set_up(%x : i64) -> i64 [binding=internal, force_inline=yes] {
  block ^entry:
    %new = call i64 @prepare(%x)
    %r = binary add i64 %new, 9
    return i64 %r
}

function @only(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @set_up(%x)
    return i64 %r
}

function @main() -> i32 {
  block ^entry:
    %v0 = call i64 @first(7)
    %w0 = binary mul i64 0, 31
    %s0 = binary add i64 %w0, %v0
    %v1 = call i64 @first(8)
    %w1 = binary mul i64 %s0, 31
    %s1 = binary add i64 %w1, %v1
    %v2 = call i64 @second(15)
    %w2 = binary mul i64 %s1, 31
    %s2 = binary add i64 %w2, %v2
    %v3 = call i64 @third(23)
    %w3 = binary mul i64 %s2, 31
    %s3 = binary add i64 %w3, %v3
    %v4 = call i64 @only(4)
    %w4 = binary mul i64 %s3, 31
    %s4 = binary add i64 %w4, %v4
    %wrong = cmp ne i64 %s4, 402732961575892904
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
