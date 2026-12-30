declare function @far(%value : i64) -> i64 [convention=win64]
function @run(%value : i64) -> i64 {
  block ^entry:
    %result = call i64 @far(%value) as (%arg0 : i64) -> i64
    return i64 %result
}
