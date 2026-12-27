# `hidden` returns its argument, but an empty assembly block may have read or
# written it on the way, so nobody knows that. The block writes no
# instructions, and what is around it is a few more, so each of the three
# calls costs more than a copy of the body: `sum` should call nothing.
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

# The limit is hidden once and the number in each round, and so is the last
# sum. Every block stays, and so does the load behind it.
function @sum(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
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

# A control: `no_inline` holds for a body with assembly too.
function @hidden_apart(%value : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $kept : i64
  block ^entry:
    %place = addr $kept
    store i64 %value, %place
    asm @look(%place)
    %after = load i64 %place
    return i64 %after
}

function @twice_apart(%value : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %one = call i64 @hidden_apart(%value)
    %two = call i64 @hidden_apart(%one)
    return i64 %two
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %sum = call i64 @sum(10)
    %a = cmp ne i64 %sum, 45
    %same = call i64 @twice_apart(6)
    %b = cmp ne i64 %same, 6
    %wrong = binary or i64 %a, %b
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
