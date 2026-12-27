# A match over an enum has a case for every value there is. Tests of the tag
# for one variant after the other end in a block that nothing reaches. That says
# more than leaving out the last test does: the table has no range to test.
function @name(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq u8 %x, 0
    branch %c0, ^a0, ^q1
  block ^q1:
    %c1 = cmp eq u8 %x, 1
    branch %c1, ^a1, ^q2
  block ^q2:
    %c2 = cmp eq u8 %x, 2
    branch %c2, ^a2, ^q3
  block ^q3:
    %c3 = cmp eq u8 %x, 3
    branch %c3, ^a3, ^q4
  block ^q4:
    %c4 = cmp eq u8 %x, 4
    branch %c4, ^a4, ^q5
  block ^q5:
    %c5 = cmp eq u8 %x, 5
    branch %c5, ^a5, ^q6
  block ^q6:
    %c6 = cmp eq u8 %x, 6
    branch %c6, ^a6, ^none
  block ^none:
    unreachable
  block ^a0:
    jump ^end
  block ^a1:
    jump ^end
  block ^a2:
    jump ^end
  block ^a3:
    jump ^end
  block ^a4:
    jump ^end
  block ^a5:
    jump ^end
  block ^a6:
    jump ^end
  block ^end:
    %r = phi i32 [^a0: 7, ^a1: 3000, ^a2: 77, ^a3: 21, ^a4: 9, ^a5: 1000, ^a6: 12]
    return i32 %r
}
# The arms do different work, so this keeps a switch. Its default stays unreachable.
function @work(%x : u8, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq u8 %x, 0
    branch %c0, ^a0, ^q1
  block ^q1:
    %c1 = cmp eq u8 %x, 1
    branch %c1, ^a1, ^q2
  block ^q2:
    %c2 = cmp eq u8 %x, 2
    branch %c2, ^a2, ^q3
  block ^q3:
    %c3 = cmp eq u8 %x, 3
    branch %c3, ^a3, ^q4
  block ^q4:
    %c4 = cmp eq u8 %x, 4
    branch %c4, ^a4, ^q5
  block ^q5:
    %c5 = cmp eq u8 %x, 5
    branch %c5, ^a5, ^q6
  block ^q6:
    %c6 = cmp eq u8 %x, 6
    branch %c6, ^a6, ^none
  block ^none:
    unreachable
  block ^a0:
    %r0 = binary add i64 %y, 1
    call void @note(%r0)
    return i64 %r0
  block ^a1:
    %r1 = binary mul i64 %y, 3
    call void @note(%r1)
    return i64 %r1
  block ^a2:
    %r2 = binary xor i64 %y, 77
    call void @note(%r2)
    return i64 %r2
  block ^a3:
    %r3 = binary shl i64 %y, 3
    call void @note(%r3)
    return i64 %r3
  block ^a4:
    %r4 = binary sub i64 %y, 9
    call void @note(%r4)
    return i64 %r4
  block ^a5:
    %r5 = binary and i64 %y, 6
    call void @note(%r5)
    return i64 %r5
  block ^a6:
    %r6 = binary or i64 %y, 8
    call void @note(%r6)
    return i64 %r6
}
# Two arms need one test. The value that does not occur may go to either.
function @sixth(%x : u8, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq u8 %x, 0
    branch %c0, ^a, ^q1
  block ^q1:
    %c1 = cmp eq u8 %x, 1
    branch %c1, ^a, ^q2
  block ^q2:
    %c2 = cmp eq u8 %x, 2
    branch %c2, ^a, ^q3
  block ^q3:
    %c3 = cmp eq u8 %x, 3
    branch %c3, ^a, ^q4
  block ^q4:
    %c4 = cmp eq u8 %x, 4
    branch %c4, ^a, ^q5
  block ^q5:
    %c5 = cmp eq u8 %x, 5
    branch %c5, ^a, ^q6
  block ^q6:
    %c6 = cmp eq u8 %x, 6
    branch %c6, ^b, ^q7
  block ^q7:
    %c7 = cmp eq u8 %x, 7
    branch %c7, ^a, ^none
  block ^none:
    unreachable
  block ^a:
    call void @note(%y)
    return i64 1
  block ^b:
    call void @note(3)
    return i64 2
}
# Here other values do occur.
function @known(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq u8 %x, 0
    branch %c0, ^a0, ^q1
  block ^q1:
    %c1 = cmp eq u8 %x, 1
    branch %c1, ^a1, ^q2
  block ^q2:
    %c2 = cmp eq u8 %x, 2
    branch %c2, ^a2, ^q3
  block ^q3:
    %c3 = cmp eq u8 %x, 3
    branch %c3, ^a3, ^q4
  block ^q4:
    %c4 = cmp eq u8 %x, 4
    branch %c4, ^a4, ^q5
  block ^q5:
    %c5 = cmp eq u8 %x, 5
    branch %c5, ^a5, ^q6
  block ^q6:
    %c6 = cmp eq u8 %x, 6
    branch %c6, ^a6, ^none
  block ^none:
    jump ^end
  block ^a0:
    jump ^end
  block ^a1:
    jump ^end
  block ^a2:
    jump ^end
  block ^a3:
    jump ^end
  block ^a4:
    jump ^end
  block ^a5:
    jump ^end
  block ^a6:
    jump ^end
  block ^end:
    %r = phi i32 [^none: -1, ^a0: 7, ^a1: 3000, ^a2: 77, ^a3: 21, ^a4: 9, ^a5: 1000, ^a6: 12]
    return i32 %r
}
global @seen : i64 = 0
function @note(%v : i64) -> void [no_inline=yes] {
  block ^entry:
    %old = load i64 @seen
    %five = binary mul i64 %old, 5
    %new = binary add i64 %five, %v
    store i64 %new, @seen
    return void
}
function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^next
  block ^next:
    %i = phi i64 [^entry: 0, ^next: %n]
    %h = phi i64 [^entry: 0, ^next: %h4]
    %x = convert trunc u8 i64 %i
    %r0 = call i32 @name(%x)
    %w0 = convert sext i64 i32 %r0
    %m0 = binary mul i64 %h, 31
    %h1 = binary add i64 %m0, %w0
    %r1 = call i64 @work(%x, 50)
    %m1 = binary mul i64 %h1, 31
    %h2 = binary add i64 %m1, %r1
    %r2 = call i64 @sixth(%x, 9)
    %m2 = binary mul i64 %h2, 31
    %h3 = binary add i64 %m2, %r2
    %past = binary add i64 %i, 3
    %y = convert trunc u8 i64 %past
    %r3 = call i32 @known(%y)
    %w3 = convert sext i64 i32 %r3
    %m3 = binary mul i64 %h3, 31
    %h4 = binary add i64 %m3, %w3
    %n = binary add i64 %i, 1
    %more = cmp ne i64 %n, 7
    branch %more, ^next, ^done
  block ^done:
    %last = call i64 @sixth(7, 4)
    %notes = load i64 @seen
    %both = binary xor i64 %h4, %notes
    %all = binary add i64 %both, %last
    %wrong = cmp ne i64 %all, 3564114084206681673
    %result = convert zext i32 i1 %wrong
    return i32 %result
}
