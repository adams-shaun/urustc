# `black_box` is an assembly block without text. It may read and write memory,
# but it keeps every register, unlike a call. So an address that does not change
# in the loop can wait in a register across it.
assembly @barrier intel readwrite 1 0 0 1 {
  operand ptr 0 -1 1 0 0 { alternative 1 0 -1 { group (rax:0) group (rcx:0) group (rsi:0) group (r8:0) } }
}

function @passed_on(%box : ptr, %times : i64) -> ptr [no_inline=yes] {
  slot $seen : ptr
  block ^entry:
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %value = index i8 %box, 16
    store ptr %value, $seen
    %place = addr $seen
    asm @barrier(%place)
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %times
    branch %again, ^round, ^done

  block ^done:
    %last = load ptr $seen
    return ptr %last
}

# A control: memory is another matter. The block may have written it.
function @read_again(%box : ptr, %times : i64) -> i64 [no_inline=yes] {
  slot $seen : ptr
  block ^entry:
    store ptr %box, $seen
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %sum = phi i64 [^entry: 0, ^round: %then]
    %value = load i64 %box
    %then = binary add i64 %sum, %value
    %place = addr $seen
    asm @barrier(%place)
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %times
    branch %again, ^round, ^done

  block ^done:
    return i64 %then
}

function @main() -> i32 [role=entry] {
  slot $box : obj<24x8>
  block ^entry:
    %box = addr $box
    store i64 7, %box
    %sum = call i64 @read_again(%box, 6)
    %wa = cmp ne i64 %sum, 42
    %last = call ptr @passed_on(%box, 3)
    %end = index i8 %box, 16
    %wb = cmp ne ptr %last, %end
    %wrong = binary or i64 %wa, %wb
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
