# With nothing left over from the last call, `skip` is zero. No test after that
# needs to be asked: the function adds one word and returns. That way gets a
# block of its own. The other one keeps all of its tests.
function @add(%state : ptr, %text : ptr) -> void [no_inline=yes] {
  block ^entry:
    %left = load i64 %state
    %sum_at = index i64 %state, 1
    %none = cmp eq i64 %left, 0
    branch %none, ^whole, ^fill
  block ^fill:
    %skip = binary sub i64 8, %left
    %first = load u8 %text
    %wide = convert zext i64 u8 %first
    %old = load i64 %sum_at
    %filled = binary xor i64 %old, %wide
    store i64 %filled, %sum_at
    jump ^whole
  block ^whole:
    %from = phi i64 [^entry: 0, ^fill: %skip]
    %rest = binary sub i64 8, %from
    %is_whole = cmp eq i64 %rest, 8
    branch %is_whole, ^word, ^end
  block ^word:
    %at = index i8 %text, %from
    %w = load i64 %at
    %s = load i64 %sum_at
    %s1 = binary add i64 %s, %w
    store i64 %s1, %sum_at
    jump ^end
  block ^end:
    %tail = binary and i64 %rest, 7
    %some = cmp ne i64 %tail, 0
    branch %some, ^bytes, ^done
  block ^bytes:
    %b_at = index i8 %text, %from
    %b = load u8 %b_at
    %bw = convert zext i64 u8 %b
    %t = load i64 %sum_at
    %t1 = binary mul i64 %t, 31
    %t2 = binary add i64 %t1, %bw
    store i64 %t2, %sum_at
    jump ^done
  block ^done:
    store i64 %tail, %state
    return void
}

# The constant answers the first test only. The second one asks for something
# else, so there is no way of its own.
function @asks_more(%state : ptr, %text : ptr) -> void [no_inline=yes] {
  block ^entry:
    %left = load i64 %state
    %sum_at = index i64 %state, 1
    %none = cmp eq i64 %left, 0
    branch %none, ^whole, ^fill
  block ^fill:
    %skip = binary sub i64 8, %left
    %first = load u8 %text
    %wide = convert zext i64 u8 %first
    store i64 %wide, %sum_at
    jump ^whole
  block ^whole:
    %from = phi i64 [^entry: 0, ^fill: %skip]
    %rest = binary sub i64 8, %from
    %w = load i64 %text
    %s = load i64 %sum_at
    %s1 = binary add i64 %s, %w
    store i64 %s1, %sum_at
    %odd = binary and i64 %s1, 1
    %is_odd = cmp ne i64 %odd, 0
    branch %is_odd, ^more, ^end
  block ^more:
    %s2 = binary mul i64 %s1, 5
    store i64 %s2, %sum_at
    jump ^end
  block ^end:
    %tail = binary and i64 %rest, 7
    store i64 %tail, %state
    return void
}

# The way goes around a loop, whose rounds would all have to be copied.
function @around(%state : ptr, %text : ptr) -> void [no_inline=yes] {
  block ^entry:
    %left = load i64 %state
    %sum_at = index i64 %state, 1
    %none = cmp eq i64 %left, 0
    branch %none, ^start, ^fill
  block ^fill:
    %first = load u8 %text
    %wide = convert zext i64 u8 %first
    store i64 %wide, %sum_at
    jump ^start
  block ^start:
    %count = phi i64 [^entry: 40, ^fill: %left]
    %s = load i64 %sum_at
    jump ^loop
  block ^loop:
    %i = phi i64 [^start: 0, ^loop: %next]
    %h = phi i64 [^start: %s, ^loop: %h2]
    %h1 = binary mul i64 %h, 31
    %h2 = binary xor i64 %h1, %i
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, %count
    branch %again, ^loop, ^done
  block ^done:
    store i64 %h2, %sum_at
    store i64 0, %state
    return void
}

# Here the way leads back to the head of a loop, where `%a` and `%b` change
# places. Both phis take their values at the same time.
function @swapped(%text : ptr, %x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %a = phi i64 [^entry: %x, ^turn: %b]
    %b = phi i64 [^entry: %y, ^turn: %a]
    %found = phi i64 [^entry: 0, ^turn: %which]
    %n = phi i64 [^entry: 0, ^turn: %next]
    %some = cmp ge i64 %found, 1
    branch %some, ^late, ^body
  block ^body:
    %at = index i8 %text, %n
    %byte = load u8 %at
    %first = cmp eq u8 %byte, 86
    branch %first, ^turn, ^other
  block ^other:
    %second = cmp eq u8 %byte, 18
    %rest = select i64 %second, 2, 0
    store volatile i64 %n, @seen
    jump ^turn
  block ^turn:
    %which = phi i64 [^body: 1, ^other: %rest]
    %next = binary add i64 %n, 1
    store volatile i64 %next, @seen
    jump ^loop
  block ^late:
    %two = cmp ge i64 %found, 2
    branch %two, ^sum, ^difference
  block ^sum:
    %twice = binary mul i64 %b, 2
    %r2 = binary add i64 %a, %twice
    return i64 %r2
  block ^difference:
    %three = binary mul i64 %b, 3
    %r = binary sub i64 %a, %three
    return i64 %r
}

global @seen : i64 [binding=internal] = 0

global @text : obj<16x8> = {
  i64 7378697629483820646
  i64 1311768467463790320
}

function @main() -> i32 {
  slot $state : obj<16x8>
  block ^entry:
    %p = addr $state
    %text = addr @text
    %sum_at = index i64 %p, 1
    store i64 11, %sum_at
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %h = phi i64 [^entry: 7, ^loop: %h3]
    %left = binary and i64 %i, 7
    store i64 %left, %p
    call void @add(%p, %text)
    %a = load i64 %sum_at
    %a2 = load i64 %p
    store i64 %left, %p
    call void @asks_more(%p, %text)
    %b = load i64 %sum_at
    %b2 = load i64 %p
    store i64 %left, %p
    call void @around(%p, %text)
    %c = load i64 %sum_at
    %m1 = binary mul i64 %h, 31
    %x1 = binary add i64 %a, %a2
    %h1 = binary add i64 %m1, %x1
    %m2 = binary mul i64 %h1, 31
    %x2 = binary add i64 %b, %b2
    %h2 = binary add i64 %m2, %x2
    %m3 = binary mul i64 %h2, 31
    %h3 = binary add i64 %m3, %c
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, 20
    branch %again, ^loop, ^done
  block ^done:
    %ok = cmp eq i64 %h3, 1498595617022633862
    branch %ok, ^turns, ^bad
  block ^turns:
    %s = call i64 @swapped(%text, 100, 7)
    %ok2 = cmp eq i64 %s, 79
    branch %ok2, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
