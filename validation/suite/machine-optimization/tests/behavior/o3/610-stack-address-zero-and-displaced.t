function @write_pair(%base : ptr, %other : ptr) -> void [no_inline=yes] {
  block ^entry:
    store i64 17, %base
    store i64 25, %other
    return void
}
function @main() -> i32 [role=entry] {
  slot $pair : obj<16x8>
  block ^entry:
    %base = addr $pair
    %other = index i64 %base, 1
    call void @write_pair(%base, %other)
    %a = load i64 %base
    %b = load i64 %other
    %sum = binary add i64 %a, %b
    %wrong = cmp ne i64 %sum, 42
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
