declare function @GetTickCount64() -> i64 [convention=win64]
declare function @report(%count : i32) -> i32 [arity=variadic, convention=win64]
function @blend(%a : i32, %b : f64, %object : obj<4x4>, %copy : ptr, %e : f32, %f : i64) -> f64 [convention=win64] {
  block ^entry:
    %first = load f64 %copy
    %sum = binary add f64 %first, %b
    return f64 %sum
}
function @twice(%callback : ptr, %value : i64) -> i64 {
  block ^entry:
    %once = call i64 %callback(%value) as (%arg0 : i64) -> i64 [convention=win64]
    %again = call i64 %callback(%once) as (%arg0 : i64) -> i64 [convention=win64]
    %ticks = call i64 @GetTickCount64()
    %printed = call i32 @report(2, %again, %ticks) as (%count : i32) -> i32 [arity=variadic, convention=win64]
    return i64 %again
}
