# A copy of `hidden` is cheaper than a call of it on this target too.
target wasm32 1

assembly @look intel readwrite 1 0 0 1 {
  operand ptr 0 -1 1 0 0 { alternative 1 0 -1 { group (rax:0) group (rcx:0) group (rdx:0) } }
  text ""
}

function @hidden(%value : i64) -> i64 [binding=internal] {
  slot $kept : i64
  block ^entry:
    %place = addr $kept
    store i64 %value, %place
    asm @look(%place)
    %after = load i64 %place
    return i64 %after
}

function @sum(%from : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %count = load i64 %from
    %limit = call i64 @hidden(%count)
    jump ^round

  block ^round:
    %n = phi i64 [^entry: 0, ^round: %up]
    %total = phi i64 [^entry: 0, ^round: %more]
    %number = call i64 @hidden(%n)
    %more = binary add i64 %total, %number
    %up = binary add i64 %n, 1
    %again = cmp ult i64 %up, %limit
    branch %again, ^round, ^done

  block ^done:
    %result = call i64 @hidden(%more)
    return i64 %result
}
