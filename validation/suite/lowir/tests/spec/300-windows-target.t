target windows 1

declare function @GetCurrentProcessId() -> i32
declare function @printf(%format : ptr) -> i32 [arity=variadic]
global @level : i32 [storage=thread_local] = 7

function @report(%format : ptr) -> i32 [arity=variadic] {
  slot $list : ptr
  block ^entry:
    %list = addr $list
    va_start %list
    %first = va_arg f64 %list
    %own = call i32 @GetCurrentProcessId()
    %level = load i32 @level
    %count = call i32 @printf(%format, %own, %level, %first)
    return i32 %count
}
