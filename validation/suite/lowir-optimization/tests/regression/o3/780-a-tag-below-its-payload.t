# A result is one number: the tag in the low half, 0 for a value, and the value
# in the upper half. On the common way of a loop the number is made with the
# tag 0, and the tests behind it ask for the tag again.
global @table : obj<64x4> = {
  i64 8589934593
  i64 17179869187
  i64 25769803781
  i64 34359738375
  i64 42949672969
  i64 51539607563
  i64 60129542157
  i64 4294967310
}
global @slow_calls : i64 = 0

function @slow(%state : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %calls = load i64 @slow_calls
    %more = binary add i64 %calls, 1
    store i64 %more, @slow_calls
    %bad = cmp eq i64 %more, 3
    branch %bad, ^failed, ^fine
  block ^fine:
    %wide = convert zext i64 u32 %state
    %half = binary ushr i64 %wide, 1
    %value = binary shl i64 %half, 32
    return i64 %value
  block ^failed:
    return i64 1
}

# The value goes on in a register. Only what @slow returns has a tag to test.
function @walk(%table : ptr, %steps : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %state = phi i32 [^entry: 1, ^more: %state_new]
    %left = phi i64 [^entry: %steps, ^more: %left_new]
    %sum = phi i64 [^entry: 0, ^more: %sum_new]
    %wide = convert zext i64 u32 %state
    %index = binary and i64 %wide, 15
    %at = index i32 %table, %index
    %entry = load i32 %at
    %big = cmp ugt u32 %entry, 12
    branch %big, ^call, ^quick
  block ^call:
    %answer = call i64 @slow(%entry)
    jump ^join
  block ^quick:
    %entry_wide = convert zext i64 u32 %entry
    %packed = binary shl i64 %entry_wide, 32
    jump ^join
  block ^join:
    %result = phi i64 [^call: %answer, ^quick: %packed]
    %tag = convert trunc u32 i64 %result
    %good = cmp eq u32 %tag, 0
    branch %good, ^value, ^error
  block ^error:
    %code = binary add i64 %sum, 1000
    jump ^second
  block ^value:
    %upper = binary ushr i64 %result, 32
    %again = binary shl i64 %upper, 32
    jump ^second
  block ^second:
    %word = phi i64 [^error: 1, ^value: %again]
    %reason = phi i64 [^error: %code, ^value: 0]
    %tag2 = convert trunc u32 i64 %word
    %good2 = cmp eq u32 %tag2, 0
    branch %good2, ^more, ^stop
  block ^more:
    %state_wide = binary ushr i64 %word, 32
    %state_new = convert trunc i32 i64 %state_wide
    %sum_new = binary add i64 %sum, %state_wide
    %left_new = binary sub i64 %left, 1
    %go_on = cmp ne i64 %left_new, 0
    branch %go_on, ^loop, ^done
  block ^stop:
    return i64 %reason
  block ^done:
    return i64 %sum_new
}

# This tag is not the same on every pass through ^quick, so it is tested.
function @varying(%table : ptr, %steps : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %state = phi i64 [^entry: 1, ^more: %state_new]
    %left = phi i64 [^entry: %steps, ^more: %left_new]
    %index = binary and i64 %state, 15
    %at = index i32 %table, %index
    %entry = load i32 %at
    %big = cmp ugt u32 %entry, 12
    branch %big, ^call, ^quick
  block ^call:
    %answer = call i64 @slow(%entry)
    jump ^join
  block ^quick:
    %entry_wide = convert zext i64 u32 %entry
    %packed = binary shl i64 %entry_wide, 31
    jump ^join
  block ^join:
    %result = phi i64 [^call: %answer, ^quick: %packed]
    %tag = convert trunc u32 i64 %result
    %good = cmp eq u32 %tag, 0
    branch %good, ^more, ^error
  block ^more:
    %upper = binary ushr i64 %result, 32
    %state_new = binary add i64 %upper, 1
    %left_new = binary sub i64 %left, 1
    %go_on = cmp ne i64 %left_new, 0
    branch %go_on, ^loop, ^done
  block ^error:
    %failed = binary add i64 %left, 500
    return i64 %failed
  block ^done:
    return i64 %state_new
}

function @main() -> i32 {
  block ^entry:
    %few = call i64 @walk(@table, 20)
    %few_ok = cmp eq i64 %few, 153
    branch %few_ok, ^two, ^bad
  block ^two:
    %many = call i64 @walk(@table, 100)
    %many_ok = cmp eq i64 %many, 1077
    branch %many_ok, ^three, ^bad
  block ^three:
    store i64 0, @slow_calls
    %odd = call i64 @varying(@table, 9)
    %odd_ok = cmp eq i64 %odd, 508
    branch %odd_ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
