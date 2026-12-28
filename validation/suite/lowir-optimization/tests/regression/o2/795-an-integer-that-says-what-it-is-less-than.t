# A load and a parameter can state that their integer is less than a number, as
# a program does that keeps one of three cases in a byte. A test against that
# number is decided and a mask of it changes nothing. The statement holds where
# the load is. When a load leaves a loop that may not reach it, the value has
# no limit any more, and a plain load that takes over the value has none either.
function @cases(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %k = load below 3 i8 %p
    %fits = cmp ult i8 %k, 3
    branch %fits, ^good, ^bad
  block ^good:
    %low = binary and i8 %k, 3
    %wide = convert zext i32 i8 %low
    %sum = binary add i32 %wide, 40
    return i32 %sum
  block ^bad:
    return i32 99
}

function @given(%k : i32 [below=4]) -> i32 [no_inline=yes] {
  block ^entry:
    %past = cmp ugt i32 %k, 3
    branch %past, ^bad, ^good
  block ^bad:
    return i32 98
  block ^good:
    %low = binary and i32 %k, 7
    %sum = binary add i32 %low, 50
    return i32 %sum
}

function @tighter(%k : i32 [below=4]) -> i32 [no_inline=yes] {
  block ^entry:
    %past = cmp ugt i32 %k, 2
    branch %past, ^last, ^other
  block ^last:
    return i32 97
  block ^other:
    %low = binary and i32 %k, 1
    return i32 %low
}

function @moved(%p : ptr [object_bytes=4], %n : i32, %use : i1) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i32 [^entry: 0, ^next: %up]
    %s = phi i32 [^entry: 0, ^next: %v]
    %more = cmp lt i32 %i, %n
    branch %more, ^body, ^done
  block ^body:
    branch %use, ^read, ^next
  block ^read:
    %k = load below 3 i32 %p
    %add = binary mul i32 %k, %i
    %r = binary add i32 %s, %add
    jump ^next
  block ^next:
    %t = phi i32 [^body: %s, ^read: %r]
    %any = load i32 %p
    %small = cmp ult i32 %any, 3
    %bit = convert zext i32 i1 %small
    %v = binary add i32 %t, %bit
    %up = binary add nowrap i32 %i, 1
    jump ^head
  block ^done:
    return i32 %s
}

function @main() -> i32 {
  slot $byte : i8
  slot $word : i32
  block ^entry:
    store volatile i8 2, $byte
    store volatile i32 7, $word
    %b = addr $byte
    %w = addr $word
    %one = call i32 @cases(%b)
    %two = call i32 @given(3)
    %three = call i32 @tighter(3)
    %four = call i32 @moved(%w, 5, 0)
    store volatile i32 2, $word
    %five = call i32 @moved(%w, 5, 1)
    %x1 = binary xor i32 %one, 42
    %x2 = binary xor i32 %two, 53
    %x3 = binary xor i32 %three, 97
    %x4 = binary xor i32 %four, 0
    %x5 = binary xor i32 %five, 25
    %a1 = binary or i32 %x1, %x2
    %a2 = binary or i32 %x3, %x4
    %a3 = binary or i32 %a1, %a2
    %a4 = binary or i32 %a3, %x5
    %wrong = cmp ne i32 %a4, 0
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
