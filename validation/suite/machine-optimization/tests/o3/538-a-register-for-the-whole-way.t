# %x and %y are loaded and then overwritten by their only reader. The
# differences live longer: they are still needed when %high is computed, which
# got its register first, because the next block reads it.
function @distances(%p : ptr, %q : ptr, %k : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %x = load f32 %p
    %p1 = index f32 %p, 1
    %y = load f32 %p1
    %p2 = index f32 %p, 2
    %z = load f32 %p2
    %a = load f32 %q
    %q1 = index f32 %q, 1
    %b = load f32 %q1
    %q2 = index f32 %q, 2
    %c = load f32 %q2
    %dx = binary sub f32 %x, %a
    %dy = binary sub f32 %y, %b
    %dz = binary sub f32 %z, %c
    %ux = binary mul f32 %k, %dx
    %uy = binary mul f32 %dy, 3.0
    %uz = binary mul f32 %dz, 5.0
    %low = binary add f32 %ux, %uy
    %high = binary add f32 %low, %uz
    %xx = binary mul f32 %dx, %dx
    %yy = binary mul f32 %dy, %dy
    %zz = binary mul f32 %dz, %dz
    %s = binary add f32 %xx, %yy
    %all = binary add f32 %s, %zz
    %far = cmp gt f32 %all, 20.0
    branch %far, ^far, ^near
  block ^far:
    %r = binary div f32 %high, %k
    return f32 %r
  block ^near:
    return f32 %high
}

global @in : obj<16x16> [binding=internal] = {
  f32 3.0
  f32 4.0
  f32 7.0
  f32 2.0
}
function @main() -> i32 {
  block ^entry:
    %in = addr @in
    %in1 = index f32 %in, 1
    %far = call f32 @distances(%in, %in1, 2.0)
    %near = call f32 @distances(%in, %in, 6.0)
    %c0 = cmp eq f32 %far, 7.0
    %c1 = cmp eq f32 %near, 0.0
    %both = binary and i32 %c0, %c1
    %r = binary xor i32 %both, 1
    return i32 %r
}
