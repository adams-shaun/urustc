# A value is copied whole into a slot of its own, a part of it decides what
# happens, and then it moves on or other parts are read. Nothing writes the
# original in between, so all of them can read that, and the copy goes.

global @seen : obj<48x8> [binding=internal] = {
  zero 48
}

function @make(%to : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=48], %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %some = binary and i64 %n, 3
    store i64 %some, %to
    %p1 = index u8 %to, 8
    %v1 = binary mul i64 %n, 11
    store i64 %v1, %p1
    %p2 = index u8 %to, 16
    %v2 = binary xor i64 %n, 21
    store i64 %v2, %p2
    %p3 = index u8 %to, 24
    store i64 3, %p3
    %p4 = index u8 %to, 32
    store i64 4, %p4
    %p5 = index u8 %to, 40
    store i64 %n, %p5
    return void
}

# The least of those that there are. The object moves in blocks, and only
# where it is kept.
function @least(%best : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=48], %count : i64) -> void [no_inline=yes] {
  slot $made : obj<48x8>
  slot $one : obj<48x8>
  block ^entry:
    store i64 0, %best
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %more]
    %again = cmp ult i64 %i, %count
    branch %again, ^body, ^done
  block ^body:
    %made = addr $made
    call void @make(%made, %i)
    %tag = load i64 $made
    %some = cmp ne i64 %tag, 0
    branch %some, ^compare, ^next
  block ^compare:
    copyobj 48x8 $made, $one
    %old = load i64 %best
    %none = cmp eq i64 %old, 0
    branch %none, ^first, ^both
  block ^first:
    copyobj 48x8 $one, %best
    jump ^next
  block ^both:
    %one = addr $one
    %key = index u8 %one, 16
    %a = load i64 %key
    %other = index u8 %best, 16
    %b = load i64 %other
    %less = cmp ult i64 %a, %b
    branch %less, ^better, ^next
  block ^better:
    copyobj 48x8 $one, %best
    jump ^next
  block ^next:
    %more = binary add i64 %i, 1
    jump ^loop
  block ^done:
    return void
}

# Only parts are read, each on its own way.
function @part(%from : ptr) -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  block ^entry:
    copyobj 48x8 %from, $one
    %tag = load i64 $one
    %odd = cmp eq i64 %tag, 1
    %one = addr $one
    branch %odd, ^left, ^right
  block ^left:
    %p1 = index u8 %one, 8
    %a = load i64 %p1
    return i64 %a
  block ^right:
    %p2 = index u8 %one, 40
    %b = load i64 %p2
    return i64 %b
}

# A copy of a copy. The block with the first one is the last in the text.
function @twice(%from : ptr, %to : ptr [alias=exclusive, object_bytes=48], %go : i64) -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  slot $two : obj<48x8>
  block ^entry:
    %test = cmp ne i64 %go, 0
    branch %test, ^copy, ^leave
  block ^second:
    copyobj 48x8 $one, $two
    %two = addr $two
    %p1 = index u8 %two, 8
    %a = load i64 %p1
    %big = cmp ugt i64 %a, 50
    branch %big, ^move, ^leave
  block ^move:
    copyobj 48x8 $two, %to
    return i64 %a
  block ^leave:
    return i64 0
  block ^copy:
    copyobj 48x8 %from, $one
    jump ^second
}

# From here on the copy keeps what the original held.
function @written(%from : ptr) -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  block ^entry:
    copyobj 48x8 %from, $one
    %p1 = index u8 %from, 8
    store i64 1000, %p1
    %one = addr $one
    %q1 = index u8 %one, 8
    %a = load i64 %q1
    return i64 %a
}

# One of the ways to the reader writes.
function @on_one_way(%from : ptr, %write : i64) -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  block ^entry:
    copyobj 48x8 %from, $one
    %test = cmp ne i64 %write, 0
    branch %test, ^change, ^read
  block ^change:
    %p5 = index u8 %from, 40
    store i64 2000, %p5
    jump ^read
  block ^read:
    %one = addr $one
    %q5 = index u8 %one, 40
    %a = load i64 %q5
    return i64 %a
}

# The write comes after the reader and before it.
function @in_a_loop(%from : ptr, %count : i64) -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  block ^entry:
    copyobj 48x8 %from, $one
    %one = addr $one
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %more]
    %sum = phi i64 [^entry: 0, ^loop: %total]
    %q2 = index u8 %one, 16
    %a = load volatile i64 %q2
    %b = load i64 %q2
    %c = binary add i64 %a, %b
    %total = binary add i64 %sum, %c
    %p2 = index u8 %from, 16
    store i64 %total, %p2
    %more = binary add i64 %i, 1
    %again = cmp ult i64 %more, %count
    branch %again, ^loop, ^done
  block ^done:
    return i64 %total
}

function @publish() -> void [no_inline=yes] {
  block ^entry:
    store volatile i64 3000, @seen
    return void
}

function @by_a_call() -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  block ^entry:
    copyobj 48x8 @seen, $one
    call void @publish()
    %a = load i64 $one
    return i64 %a
}

# The two may be the same object, or overlap.
function @moved(%from : ptr, %to : ptr) -> i64 [no_inline=yes] {
  slot $one : obj<48x8>
  block ^entry:
    copyobj 48x8 %from, $one
    copyobj 48x8 $one, %to
    %one = addr $one
    %q1 = index u8 %one, 8
    %a = load i64 %q1
    return i64 %a
}

function @main() -> i32 [role=entry] {
  slot $a : obj<48x8>
  slot $b : obj<48x8>
  slot $row : obj<96x8>
  block ^entry:
    %a = addr $a
    %b = addr $b
    call void @least(%a, 40)
    %a5p = index u8 %a, 40
    %a5 = load i64 %a5p
    %t0 = cmp ne i64 %a5, 21
    %r0 = convert zext i64 i1 %t0
    call void @make(%a, 5)
    %x1 = call i64 @part(%a)
    %t1 = cmp ne i64 %x1, 55
    %e1 = convert zext i64 i1 %t1
    %r1 = binary or i64 %r0, %e1
    call void @make(%b, 6)
    %x2 = call i64 @part(%b)
    %t2 = cmp ne i64 %x2, 6
    %e2 = convert zext i64 i1 %t2
    %r2 = binary or i64 %r1, %e2
    %x3 = call i64 @twice(%a, %b, 1)
    %b2p = index u8 %b, 16
    %b2 = load i64 %b2p
    %y3 = binary add i64 %x3, %b2
    %t3 = cmp ne i64 %y3, 71
    %e3 = convert zext i64 i1 %t3
    %r3 = binary or i64 %r2, %e3
    %x4 = call i64 @written(%a)
    %t4 = cmp ne i64 %x4, 55
    %e4 = convert zext i64 i1 %t4
    %r4 = binary or i64 %r3, %e4
    %x5 = call i64 @on_one_way(%a, 1)
    %t5 = cmp ne i64 %x5, 5
    %e5 = convert zext i64 i1 %t5
    %r5 = binary or i64 %r4, %e5
    %x6 = call i64 @in_a_loop(%a, 4)
    %t6 = cmp ne i64 %x6, 128
    %e6 = convert zext i64 i1 %t6
    %r6 = binary or i64 %r5, %e6
    call void @make(@seen, 7)
    %x7 = call i64 @by_a_call()
    %t7 = cmp ne i64 %x7, 3
    %e7 = convert zext i64 i1 %t7
    %r7 = binary or i64 %r6, %e7
    %row = addr $row
    call void @make(%row, 9)
    %x8 = call i64 @moved(%row, %row)
    %t8 = cmp ne i64 %x8, 99
    %e8 = convert zext i64 i1 %t8
    %r8 = binary or i64 %r7, %e8
    %next = index u8 %row, 8
    %x9 = call i64 @moved(%row, %next)
    %t9 = cmp ne i64 %x9, 99
    %e9 = convert zext i64 i1 %t9
    %r9 = binary or i64 %r8, %e9
    %n2p = index u8 %row, 16
    %n2 = load i64 %n2p
    %t10 = cmp ne i64 %n2, 99
    %e10 = convert zext i64 i1 %t10
    %r10 = binary or i64 %r9, %e10
    %code = convert trunc i32 i64 %r10
    return i32 %code
}
