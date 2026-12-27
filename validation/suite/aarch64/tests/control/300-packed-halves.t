function @low(%p : ptr) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %v = load v128 %p
    %n = vector packssdw %v, %v
    %w = vector toi64 %n
    return i64 %w
}
function @both(%p : ptr, %q : ptr) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %v = load v128 %p
    %u = load v128 %q
    %n = vector packssdw %v, %u
    %h = vector punpckhqdq %n, %n
    %w = vector toi64 %h
    return i64 %w
}
function @main() -> i32 [role=entry, binding=strong, keep_alias=yes] {
  slot $p : obj<16x16>
  slot $q : obj<16x16>
  block ^entry:
    %p = addr $p
    %q = addr $q
    %p8 = index i8 %p, 8
    %q8 = index i8 %q, 8
    store i64 -4294967295, %p
    store i64 429496729600007, %p8
    store i64 12884901890, %q
    store i64 21474836484, %q8
    %low = call i64 @low(%p)
    %both = call i64 @both(%p, %q)
    %a = cmp ne i64 %low, 9223090596237737985
    %b = cmp ne i64 %both, 1407392063619074
    %ab = binary or i1 %a, %b
    %exit = convert zext i32 i1 %ab
    return i32 %exit
}
