# A number has one reader, and more of them behind a branch. If it is loaded
# again there, each load is an operand of an instruction on this target.
global @p : obj<16x8> = zero

function @rare(%a : ptr, %k : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %x = load f32 %a
    %a1 = index f32 %a, 1
    %y = load f32 %a1
    %d = binary sub f32 %k, %x
    %c = cmp gt f32 %d, %y
    branch %c, ^then, ^else
  block ^then:
    %e = binary mul f32 %d, %k
    %f = binary add f32 %e, %x
    %g = binary div f32 %f, %y
    return f32 %g
  block ^else:
    return f32 %d
}

# Something else may be there by now.
function @stored(%a : ptr, %b : ptr, %k : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %x = load f32 %a
    %d = binary sub f32 %k, %x
    %c = cmp gt f32 %d, 1.0
    branch %c, ^then, ^else
  block ^then:
    store f32 %d, %b
    %e = binary mul f32 %d, %k
    %f = binary add f32 %e, %x
    return f32 %f
  block ^else:
    return f32 %d
}
# One of the two ways to the reader stores.
function @on_one_way(%a : ptr, %b : ptr, %k : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %x = load f32 %a
    %d = binary sub f32 %k, %x
    %c = cmp gt f32 %d, 1.0
    branch %c, ^then, ^done
  block ^then:
    %c2 = cmp gt f32 %d, 2.0
    branch %c2, ^store, ^join
  block ^store:
    store f32 %k, %b
    jump ^join
  block ^join:
    %v = phi f32 [^then: 1.0, ^store: %d]
    %f = binary mul f32 %v, %x
    return f32 %f
  block ^done:
    return f32 %d
}
# In the loop the number is needed more often than here.
function @in_a_loop(%a : ptr, %k : f32, %n : i32) -> f32 [no_inline=yes] {
  block ^entry:
    %x = load f32 %a
    %d = binary sub f32 %k, %x
    %c = cmp gt i32 %n, 0
    branch %c, ^body, ^done
  block ^body:
    %i = phi i32 [^entry: 0, ^body: %next]
    %s = phi f32 [^entry: %d, ^body: %t]
    %h = binary mul f32 %s, 0.5
    %t = binary add f32 %h, %x
    %next = binary add i32 %i, 1
    %again = cmp lt i32 %next, %n
    branch %again, ^body, ^done
  block ^done:
    %r = phi f32 [^entry: %d, ^body: %t]
    return f32 %r
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %p = addr @p
    %p1 = index f32 %p, 1
    store f32 2.0, %p
    store f32 4.0, %p1
    %r0 = call f32 @rare(%p, 10.0)
    %c0 = cmp eq f32 %r0, 20.5
    %r1 = call f32 @rare(%p, 5.0)
    %c1 = cmp eq f32 %r1, 3.0
    %r2 = call f32 @stored(%p, %p, 10.0)
    %c2 = cmp eq f32 %r2, 82.0
    store f32 2.0, %p
    %r3 = call f32 @on_one_way(%p, %p, 10.0)
    %c3 = cmp eq f32 %r3, 16.0
    store f32 2.0, %p
    %r4 = call f32 @on_one_way(%p, %p, 3.5)
    %c4 = cmp eq f32 %r4, 2.0
    %r5 = call f32 @in_a_loop(%p, 10.0, 2)
    %c5 = cmp eq f32 %r5, 5.0
    %a0 = binary and i32 %c0, %c1
    %a1 = binary and i32 %a0, %c2
    %a2 = binary and i32 %a1, %c3
    %a3 = binary and i32 %a2, %c4
    %a4 = binary and i32 %a3, %c5
    %r = binary xor i32 %a4, 1
    return i32 %r
}
