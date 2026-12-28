# Only an integer parameter can state a limit.
function @f(%p : ptr [below=3]) -> i32 {
  block ^entry:
    return i32 0
}

function @main() -> i32 {
  block ^entry:
    return i32 0
}
