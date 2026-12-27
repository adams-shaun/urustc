target wasm32 1

assembly @empty_text intel readwrite 1 0 0 1 {
  operand ptr 0 -1 1 0 0 {
    alternative 1 0 -1 {
      group (rax:0)
      group (rcx:0)
    }
  }
}

function @observe(%value : ptr, %times : u32) -> void {
  slot $seen : ptr

  block ^entry:
    %place = addr $seen
    %any = cmp ne u32 %times, 0
    branch %any, ^head, ^done

  block ^head:
    %left = phi u32 [^entry: %times, ^head: %rest]
    store ptr %value, %place
    asm @empty_text(%place)
    %rest = binary sub u32 %left, 1
    %more = cmp ne u32 %rest, 0
    branch %more, ^head, ^done

  block ^done:
    return void
}

function @observe_each(%values : ptr, %count : u32) -> void {
  block ^entry:
    %any = cmp ne u32 %count, 0
    branch %any, ^head, ^done

  block ^head:
    %at = phi u32 [^entry: 0, ^head: %next]
    %value = index inbounds i32 %values, %at
    %old = load i32 %value
    %new = binary add i32 %old, 1
    store i32 %new, %value
    asm @empty_text(%value)
    %next = binary add nowrap u32 %at, 1
    %more = cmp ne u32 %next, %count
    branch %more, ^head, ^done

  block ^done:
    return void
}
