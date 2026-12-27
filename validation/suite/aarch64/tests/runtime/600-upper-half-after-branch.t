function @wide(%a : i128) -> i128 [linkage=c, binding=strong] {
  block ^entry:
    %b = binary mul i128 %a, 7
    return i128 %b
}
function @upper_if_low(%a : i128) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %w = call i128 @wide(%a)
    %l = convert trunc u32 i128 %w
    branch %l, ^some, ^none
  block ^none:
    return i64 2
  block ^some:
    %u = binary ushr i128 %w, 64
    %h = convert trunc i64 i128 %u
    return i64 %h
}
function @main() -> i32 [role=entry, binding=strong, keep_alias=yes] {
  block ^entry:
    %taken = call i64 @upper_if_low(36893488147419103233)
    %skipped = call i64 @upper_if_low(36893488147419103232)
    %a = cmp ne i64 %taken, 14
    %b = cmp ne i64 %skipped, 2
    %ab = binary or i1 %a, %b
    %exit = convert zext i32 i1 %ab
    return i32 %exit
}
