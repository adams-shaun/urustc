# A loop with a call. What is computed before the loop has to be kept across the
# call, in a register that the call preserves or on the stack.
global @seen : obj<8x8> = zero

function @take(%x : f32) -> void [no_inline=yes] {
  block ^entry:
    %p = addr @seen
    %old = load f32 %p
    %half = binary mul f32 %old, 0.5
    %new = binary add f32 %half, %x
    store f32 %new, %p
    return void
}
function @take_int(%x : i64) -> void [no_inline=yes] {
  block ^entry:
    %p = addr @seen
    %old = load i64 %p
    %more = binary mul i64 %old, 31
    %new = binary add i64 %more, %x
    store i64 %new, %p
    return void
}

# Nothing else reads the three numbers. Their sum is one value to keep.
function @only_the_sum(%a : ptr, %n : i32) -> void [no_inline=yes] {
  block ^entry:
    %x = load f32 %a
    %a1 = index f32 %a, 1
    %y = load f32 %a1
    %a2 = index f32 %a, 2
    %z = load f32 %a2
    jump ^body
  block ^body:
    %i = phi i32 [^entry: 0, ^body: %next]
    %xy = binary add f32 %x, %y
    %sum = binary add f32 %xy, %z
    call void @take(%sum)
    %next = binary add i32 %i, 1
    %again = cmp lt i32 %next, %n
    branch %again, ^body, ^done
  block ^done:
    return void
}
# The same with a parameter.
function @a_parameter(%x : i64, %n : i32) -> void [no_inline=yes] {
  block ^entry:
    jump ^body
  block ^body:
    %i = phi i32 [^entry: 0, ^body: %next]
    %up = binary add i64 %x, 40
    %flipped = binary xor i64 %up, 5
    call void @take_int(%flipped)
    %next = binary add i32 %i, 1
    %again = cmp lt i32 %next, %n
    branch %again, ^body, ^done
  block ^done:
    return void
}
# Both numbers are needed in the loop anyway. The sum would be a third value.
function @the_parts_too(%a : ptr, %n : i32) -> void [no_inline=yes] {
  block ^entry:
    %x = load i64 %a
    %a1 = index i64 %a, 1
    %y = load i64 %a1
    jump ^body
  block ^body:
    %i = phi i32 [^entry: 0, ^body: %next]
    %sum = binary add i64 %x, %y
    call void @take_int(%sum)
    call void @take_int(%x)
    call void @take_int(%y)
    %next = binary add i32 %i, 1
    %again = cmp lt i32 %next, %n
    branch %again, ^body, ^done
  block ^done:
    return void
}

global @in : obj<16x16> = {
  f32 1.5
  f32 2.25
  f32 3.0
  f32 -7.0
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %in = addr @in
    %seen = addr @seen
    call void @only_the_sum(%in, 3)
    %first = load f32 %seen
    %c0 = cmp eq f32 %first, 11.8125
    store i64 3, %seen
    call void @a_parameter(2, 2)
    %second = load i64 %seen
    %c1 = cmp eq i64 %second, 4387
    store i64 1, %seen
    call void @the_parts_too(%in, 1)
    %x = load i64 %in
    %in8 = index i64 %in, 1
    %y = load i64 %in8
    %s = binary add i64 %x, %y
    %h0 = binary add i64 31, %s
    %h1 = binary mul i64 %h0, 31
    %h2 = binary add i64 %h1, %x
    %h3 = binary mul i64 %h2, 31
    %h4 = binary add i64 %h3, %y
    %third = load i64 %seen
    %c2 = cmp eq i64 %third, %h4
    %c01 = binary and i32 %c0, %c1
    %c = binary and i32 %c01, %c2
    %r = binary xor i32 %c, 1
    return i32 %r
}
