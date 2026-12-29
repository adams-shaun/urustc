# A long function with one caller, that has something to clean up. Moving it
# to that caller copies nothing and saves the call.

declare global @__external_rtti_vtable____class_type_info [role=rtti_class, binding=strong, object=_ZTVN10__cxxabiv117__class_type_infoE]

declare function @__external_runtime____cxa_allocate_exception(%arg0 : i64) -> ptr [role=eh_allocate_exception, linkage=c, binding=strong, object=__cxa_allocate_exception]
declare function @__external_runtime____cxa_throw(%arg0 : ptr, %arg1 : ptr, %arg2 : ptr) -> void [return=noreturn, role=eh_throw, linkage=c, binding=strong, object=__cxa_throw]
declare function @__external_runtime____cxa_begin_catch(%arg0 : ptr) -> ptr [role=eh_begin_catch, linkage=c, binding=strong, object=__cxa_begin_catch]
declare function @__external_runtime____cxa_end_catch() -> void [role=eh_end_catch, linkage=c, binding=strong, object=__cxa_end_catch]

global @__typeinfo_name__struct_Err [storage=readonly, binding=weak, object=_ZTS3Err] = {
  i8 51
  i8 69
  i8 114
  i8 114
  i8 0
}
global @__rtti_struct_Err [storage=readonly, binding=weak, object=_ZTI3Err] = {
  ptr addr @__external_rtti_vtable____class_type_info + 16
  ptr addr @__typeinfo_name__struct_Err
}

global @seen : i64 [binding=internal] = zero
global @cleaned : i64 [binding=internal] = zero

function @take(%x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %old = load i64 @seen
    %turned = binary mul i64 %old, 31
    %new = binary add i64 %turned, %x
    store i64 %new, @seen
    %bad = cmp eq i64 %x, 13
    branch %bad, ^throw, ^done
  block ^throw:
    %e = call ptr @__external_runtime____cxa_allocate_exception(8)
    store i64 -1, %e
    %info = addr @__rtti_struct_Err
    call void @__external_runtime____cxa_throw(%e, %info, 0)
    unreachable
  block ^done:
    return void
}

function @straight(%x : i64, %y : i64) -> i64 [binding=internal] {
  block ^entry:
    eh_cleanup ^cleanup
    call void @take(%y)
    eh_end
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
    %mb7 = binary ushr i64 %ma7, 20
    %mc7 = binary xor i64 %ma7, %mb7
    %md7 = binary add i64 %mc7, %md6
    %ma8 = binary mul i64 %md7, 2654435777
    %mb8 = binary ushr i64 %ma8, 21
    %mc8 = binary xor i64 %ma8, %mb8
    %md8 = binary add i64 %mc8, %md7
    %ma9 = binary mul i64 %md8, 2654435779
    %mb9 = binary ushr i64 %ma9, 22
    %mc9 = binary xor i64 %ma9, %mb9
    %md9 = binary add i64 %mc9, %md8
    %ma10 = binary mul i64 %md9, 2654435781
    %mb10 = binary ushr i64 %ma10, 23
    %mc10 = binary xor i64 %ma10, %mb10
    %md10 = binary add i64 %mc10, %md9
    %ma11 = binary mul i64 %md10, 2654435783
    %mb11 = binary ushr i64 %ma11, 24
    %mc11 = binary xor i64 %ma11, %mb11
    %md11 = binary add i64 %mc11, %md10
    %ma12 = binary mul i64 %md11, 2654435785
    %mb12 = binary ushr i64 %ma12, 25
    %mc12 = binary xor i64 %ma12, %mb12
    %md12 = binary add i64 %mc12, %md11
    %ma13 = binary mul i64 %md12, 2654435787
    %mb13 = binary ushr i64 %ma13, 26
    %mc13 = binary xor i64 %ma13, %mb13
    %md13 = binary add i64 %mc13, %md12
    %ma14 = binary mul i64 %md13, 2654435789
    %mb14 = binary ushr i64 %ma14, 27
    %mc14 = binary xor i64 %ma14, %mb14
    %md14 = binary add i64 %mc14, %md13
    %ma15 = binary mul i64 %md14, 2654435791
    %mb15 = binary ushr i64 %ma15, 28
    %mc15 = binary xor i64 %ma15, %mb15
    %md15 = binary add i64 %mc15, %md14
    call void @take(%md15)
    return i64 %md15
  block ^cleanup:
    store i64 %y, @cleaned
    eh_end
    resume
}
# Its rounds take longer than the call, and in its caller they would share the
# registers with everything else there.
function @rounds(%x : i64, %y : i64, %n : i64) -> i64 [binding=internal] {
  block ^entry:
    jump ^round
  block ^round:
    %i = phi i64 [^entry: 0, ^after: %next]
    %s = phi i64 [^entry: %x, ^after: %nd13]
    eh_cleanup ^cleanup
    call void @take(%y)
    eh_end
    jump ^after
  block ^after:
    %na0 = binary mul i64 %s, 2654435761
    %nb0 = binary ushr i64 %na0, 13
    %nc0 = binary xor i64 %na0, %nb0
    %nd0 = binary add i64 %nc0, %s
    %na1 = binary mul i64 %nd0, 2654435763
    %nb1 = binary ushr i64 %na1, 14
    %nc1 = binary xor i64 %na1, %nb1
    %nd1 = binary add i64 %nc1, %nd0
    %na2 = binary mul i64 %nd1, 2654435765
    %nb2 = binary ushr i64 %na2, 15
    %nc2 = binary xor i64 %na2, %nb2
    %nd2 = binary add i64 %nc2, %nd1
    %na3 = binary mul i64 %nd2, 2654435767
    %nb3 = binary ushr i64 %na3, 16
    %nc3 = binary xor i64 %na3, %nb3
    %nd3 = binary add i64 %nc3, %nd2
    %na4 = binary mul i64 %nd3, 2654435769
    %nb4 = binary ushr i64 %na4, 17
    %nc4 = binary xor i64 %na4, %nb4
    %nd4 = binary add i64 %nc4, %nd3
    %na5 = binary mul i64 %nd4, 2654435771
    %nb5 = binary ushr i64 %na5, 18
    %nc5 = binary xor i64 %na5, %nb5
    %nd5 = binary add i64 %nc5, %nd4
    %na6 = binary mul i64 %nd5, 2654435773
    %nb6 = binary ushr i64 %na6, 19
    %nc6 = binary xor i64 %na6, %nb6
    %nd6 = binary add i64 %nc6, %nd5
    %na7 = binary mul i64 %nd6, 2654435775
    %nb7 = binary ushr i64 %na7, 20
    %nc7 = binary xor i64 %na7, %nb7
    %nd7 = binary add i64 %nc7, %nd6
    %na8 = binary mul i64 %nd7, 2654435777
    %nb8 = binary ushr i64 %na8, 21
    %nc8 = binary xor i64 %na8, %nb8
    %nd8 = binary add i64 %nc8, %nd7
    %na9 = binary mul i64 %nd8, 2654435779
    %nb9 = binary ushr i64 %na9, 22
    %nc9 = binary xor i64 %na9, %nb9
    %nd9 = binary add i64 %nc9, %nd8
    %na10 = binary mul i64 %nd9, 2654435781
    %nb10 = binary ushr i64 %na10, 23
    %nc10 = binary xor i64 %na10, %nb10
    %nd10 = binary add i64 %nc10, %nd9
    %na11 = binary mul i64 %nd10, 2654435783
    %nb11 = binary ushr i64 %na11, 24
    %nc11 = binary xor i64 %na11, %nb11
    %nd11 = binary add i64 %nc11, %nd10
    %na12 = binary mul i64 %nd11, 2654435785
    %nb12 = binary ushr i64 %na12, 25
    %nc12 = binary xor i64 %na12, %nb12
    %nd12 = binary add i64 %nc12, %nd11
    %na13 = binary mul i64 %nd12, 2654435787
    %nb13 = binary ushr i64 %na13, 26
    %nc13 = binary xor i64 %na13, %nb13
    %nd13 = binary add i64 %nc13, %nd12
    %next = binary add i64 %i, 1
    %more = cmp lt i64 %next, %n
    branch %more, ^round, ^done
  block ^done:
    return i64 %nd13
  block ^cleanup:
    store i64 %i, @cleaned
    eh_end
    resume
}

function @first(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    call void @take(%x)
    %r = call i64 @straight(%x, %y)
    %last = binary xor i64 %r, %y
    return i64 %last
}
function @second(%x : i64, %y : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    call void @take(%x)
    %r = call i64 @rounds(%x, %y, %n)
    %last = binary xor i64 %r, %y
    return i64 %last
}

function @thrown(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    eh_try ^caught
    %r = call i64 @first(%x, %y)
    eh_end
    return i64 %r
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    %code = load i64 %object
    call void @__external_runtime____cxa_end_catch()
    return i64 %code
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @thrown(5, 7)
    %b = call i64 @second(5, 7, 3)
    %seen = load i64 @seen
    %c0 = cmp eq i64 %a, 9120637621937405257
    %c1 = cmp eq i64 %b, -8235103134867168574
    %c2 = cmp eq i64 %seen, 3438544224752802798
    %c = call i64 @thrown(5, 13)
    %c3 = cmp eq i64 %c, -1
    %cleaned = load i64 @cleaned
    %c4 = cmp eq i64 %cleaned, 13
    %a0 = binary and i32 %c0, %c1
    %a1 = binary and i32 %a0, %c2
    %a2 = binary and i32 %a1, %c3
    %a3 = binary and i32 %a2, %c4
    %r = binary xor i32 %a3, 1
    return i32 %r
}
