# The sine and the cosine of a constant are constants. The comparison with the
# nearest f32 is then one as well.
declare function @sinf(%x : f32) -> f32 [linkage=c, binding=strong, object=sinf]
declare function @cosf(%x : f32) -> f32 [linkage=c, binding=strong, object=cosf]

function @of_5_degrees() -> i32 {
  block ^entry:
    %r = call f32 @cosf(0.0872664675116539)
    %c = cmp eq f32 %r, 0.9961947202682495
    return i32 %c
}
function @of_a_third() -> i32 {
  block ^entry:
    %r = call f32 @sinf(0.3333333432674408)
    %c = cmp eq f32 %r, 0.3271947205066681
    return i32 %c
}
function @of_negative() -> i32 {
  block ^entry:
    %r = call f32 @cosf(-2.5)
    %c = cmp eq f32 %r, -0.8011435866355896
    return i32 %c
}
function @of_many_turns() -> i32 {
  block ^entry:
    %r = call f32 @sinf(1000.0)
    %c = cmp eq f32 %r, 0.8268795609474182
    return i32 %c
}
function @of_zero() -> i32 {
  block ^entry:
    %r = call f32 @cosf(0.0)
    %c = cmp eq f32 %r, 1.0
    return i32 %c
}
function @of_near_a_half_turn() -> i32 {
  block ^entry:
    %r = call f32 @sinf(3.1415927410125732)
    %c = cmp eq f32 %r, -8.742277657347586e-08
    return i32 %c
}
function @of_near_a_quarter_turn() -> i32 {
  block ^entry:
    %r = call f32 @cosf(1.5707963705062866)
    %c = cmp eq f32 %r, -4.371138828673793e-08
    return i32 %c
}
# Its sign shows in the quotient.
function @of_negative_zero() -> i32 {
  block ^entry:
    %r = call f32 @sinf(-0.0)
    %q = binary div f32 1.0, %r
    %c = cmp lt f32 %q, 0.0
    return i32 %c
}

# The cosine of an infinite angle is an error that errno tells.
function @of_infinity() -> f32 {
  block ^entry:
    %r = call f32 @cosf(inf)
    return f32 %r
}
function @of_any(%x : f32) -> f32 {
  block ^entry:
    %r = call f32 @sinf(%x)
    return f32 %r
}
