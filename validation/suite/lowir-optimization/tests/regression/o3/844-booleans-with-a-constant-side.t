# Two Booleans are compared, and on one way in the left one is true. What is known
# of the right one may answer the test there. In `made` that is not enough: it is
# true or false by the way it is made, so the test has to stay. In `asked` an
# earlier branch told the two apart.
global @log : i64 [binding=internal] = 0
function @note(%k : i64) -> void [no_inline=yes] {
  block ^entry:
    %at = addr @log
    %old = load i64 %at
    %more = binary mul i64 %old, 31
    %new = binary add i64 %more, %k
    store i64 %new, %at
    return void
}
function @made(%n : i64, %m : i64, %other : i1) -> i64 [no_inline=yes] {
  slot $right : i1
  slot $left : i1
  block ^entry:
    switch %m, ^other, 0:^zero, 1:^one
  block ^zero:
    call void @note(5)
    store i1 1, $right
    jump ^joined
  block ^one:
    call void @note(6)
    store i1 0, $right
    jump ^joined
  block ^other:
    call void @note(7)
    store i1 1, $right
    jump ^joined
  block ^joined:
    %over = cmp ugt i64 %n, 3
    branch %over, ^large, ^small
  block ^large:
    call void @note(1)
    store i1 1, $left
    jump ^compare
  block ^small:
    call void @note(2)
    store i1 %other, $left
    jump ^compare
  block ^compare:
    %l = load i1 $left
    %r = load i1 $right
    %same = cmp eq i1 %l, %r
    %answer = convert trunc i1 i64 %same
    branch %answer, ^yes, ^no
  block ^yes:
    call void @note(3)
    %a = binary add i64 %n, 100
    return i64 %a
  block ^no:
    call void @note(4)
    %b = binary mul i64 %n, 7
    return i64 %b
}
function @asked(%n : i64, %right : i1, %other : i1) -> i64 [no_inline=yes] {
  slot $left : i1
  block ^entry:
    branch %right, ^set, ^clear
  block ^set:
    call void @note(8)
    %over1 = cmp ugt i64 %n, 3
    branch %over1, ^large1, ^small1
  block ^large1:
    call void @note(1)
    store i1 1, $left
    jump ^compare1
  block ^small1:
    call void @note(2)
    store i1 %other, $left
    jump ^compare1
  block ^compare1:
    %l1 = load i1 $left
    %differ1 = cmp ne i1 %l1, %right
    %answer1 = convert trunc i1 i64 %differ1
    branch %answer1, ^yes, ^no
  block ^clear:
    call void @note(9)
    %over2 = cmp ugt i64 %n, 3
    branch %over2, ^large2, ^small2
  block ^large2:
    call void @note(1)
    store i1 1, $left
    jump ^compare2
  block ^small2:
    call void @note(2)
    store i1 %other, $left
    jump ^compare2
  block ^compare2:
    %l2 = load i1 $left
    %differ2 = cmp ne i1 %l2, %right
    %answer2 = convert trunc i1 i64 %differ2
    branch %answer2, ^yes, ^no
  block ^yes:
    call void @note(3)
    %a = binary add i64 %n, 200
    return i64 %a
  block ^no:
    call void @note(4)
    %b = binary mul i64 %n, 9
    return i64 %b
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %s0 = copy i64 0
    %r1 = call i64 @made(3, 0, 0)
    %t1 = binary mul i64 %s0, 3
    %s1 = binary add i64 %t1, %r1
    %r2 = call i64 @made(3, 1, 0)
    %t2 = binary mul i64 %s1, 3
    %s2 = binary add i64 %t2, %r2
    %r3 = call i64 @made(3, 2, 0)
    %t3 = binary mul i64 %s2, 3
    %s3 = binary add i64 %t3, %r3
    %r4 = call i64 @asked(3, 0, 0)
    %t4 = binary mul i64 %s3, 3
    %s4 = binary add i64 %t4, %r4
    %r5 = call i64 @asked(3, 1, 0)
    %t5 = binary mul i64 %s4, 3
    %s5 = binary add i64 %t5, %r5
    %r6 = call i64 @made(3, 0, 1)
    %t6 = binary mul i64 %s5, 3
    %s6 = binary add i64 %t6, %r6
    %r7 = call i64 @made(3, 1, 1)
    %t7 = binary mul i64 %s6, 3
    %s7 = binary add i64 %t7, %r7
    %r8 = call i64 @made(3, 2, 1)
    %t8 = binary mul i64 %s7, 3
    %s8 = binary add i64 %t8, %r8
    %r9 = call i64 @asked(3, 0, 1)
    %t9 = binary mul i64 %s8, 3
    %s9 = binary add i64 %t9, %r9
    %r10 = call i64 @asked(3, 1, 1)
    %t10 = binary mul i64 %s9, 3
    %s10 = binary add i64 %t10, %r10
    %r11 = call i64 @made(4, 0, 0)
    %t11 = binary mul i64 %s10, 3
    %s11 = binary add i64 %t11, %r11
    %r12 = call i64 @made(4, 1, 0)
    %t12 = binary mul i64 %s11, 3
    %s12 = binary add i64 %t12, %r12
    %r13 = call i64 @made(4, 2, 0)
    %t13 = binary mul i64 %s12, 3
    %s13 = binary add i64 %t13, %r13
    %r14 = call i64 @asked(4, 0, 0)
    %t14 = binary mul i64 %s13, 3
    %s14 = binary add i64 %t14, %r14
    %r15 = call i64 @asked(4, 1, 0)
    %t15 = binary mul i64 %s14, 3
    %s15 = binary add i64 %t15, %r15
    %r16 = call i64 @made(4, 0, 1)
    %t16 = binary mul i64 %s15, 3
    %s16 = binary add i64 %t16, %r16
    %r17 = call i64 @made(4, 1, 1)
    %t17 = binary mul i64 %s16, 3
    %s17 = binary add i64 %t17, %r17
    %r18 = call i64 @made(4, 2, 1)
    %t18 = binary mul i64 %s17, 3
    %s18 = binary add i64 %t18, %r18
    %r19 = call i64 @asked(4, 0, 1)
    %t19 = binary mul i64 %s18, 3
    %s19 = binary add i64 %t19, %r19
    %r20 = call i64 @asked(4, 1, 1)
    %t20 = binary mul i64 %s19, 3
    %s20 = binary add i64 %t20, %r20
    %at = addr @log
    %log = load i64 %at
    %first = cmp ne i64 %s20, 71719880778
    %second = cmp ne i64 %log, 5236132846258039039
    %late = select i32 %second, 2, 0
    %rc = select i32 %first, 1, %late
    return i32 %rc
}
