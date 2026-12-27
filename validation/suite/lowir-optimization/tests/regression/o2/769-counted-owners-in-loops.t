declare function @destroy(%object : ptr) -> void

function @release(%owner : ptr) -> void {
  block ^entry:
    %object = load ptr %owner
    %left = atomic_add_fetch i64 %object, -1, 5
    %last = cmp eq i64 %left, 0
    branch unlikely %last, ^free, ^done

  block ^free:
    call void @destroy(%object)
    return void

  block ^done:
    return void
}

function @take_turn(%lock : ptr, %limit : u32) -> u32 [inline_hint=yes] {
  block ^entry:
    %turns = index inbounds i8 %lock, 8
    %waiting = index inbounds i8 %lock, 12
    %turn = atomic_add_fetch u32 %turns, 1, 0
    %others = atomic_add_fetch u32 %waiting, 1, 0
    %sum = binary add u32 %turn, %others
    %part = binary and u32 %sum, %limit
    %mixed = binary xor u32 %part, %turn
    return u32 %mixed
}

function @release_all(%owners : ptr, %count : i64) -> void {
  block ^entry:
    %any = cmp ne i64 %count, 0
    branch %any, ^head, ^done

  block ^head:
    %at = phi i64 [^entry: 0, ^head: %next]
    %owner = index inbounds ptr %owners, %at
    call void @release(%owner)
    %next = binary add nowrap i64 %at, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^head, ^done

  block ^done:
    return void
}

function @release_three(%a : ptr, %b : ptr, %c : ptr) -> void {
  block ^entry:
    call void @release(%a)
    call void @release(%b)
    call void @release(%c)
    return void
}

function @two_turns(%a : ptr, %b : ptr, %limit : u32) -> u32 {
  block ^entry:
    %first = call u32 @take_turn(%a, %limit)
    %second = call u32 @take_turn(%b, %limit)
    %both = binary add u32 %first, %second
    return u32 %both
}

global @threads : i32 = 1

declare function @destroy_other(%object : ptr) -> void

function @release_checked(%owner : ptr) -> void {
  block ^entry:
    %object = load ptr %owner
    %none = cmp eq ptr %object, 0
    branch %none, ^done, ^ask

  block ^ask:
    %used = index inbounds i8 %object, 8
    %many = load i32 @threads
    %single = cmp eq i32 %many, 0
    branch %single, ^alone, ^shared

  block ^alone:
    %old = load i32 %used
    %less = binary sub i32 %old, 1
    store i32 %less, %used
    jump ^test

  block ^shared:
    %left = atomic_add_fetch i32 %used, -1, 4
    %was = binary add i32 %left, 1
    jump ^test

  block ^test:
    %count = phi i32 [^alone: %old, ^shared: %was]
    %last = cmp eq i32 %count, 1
    branch unlikely %last, ^free, ^done

  block ^free:
    %table = load ptr %object
    %entry = index inbounds i8 %table, 16
    %destroy = load ptr %entry
    call void %destroy(%object) as (%this : ptr) -> void
    %weak = index inbounds i8 %object, 12
    %held = load i32 %weak
    %free = cmp eq i32 %held, 1
    branch %free, ^whole, ^done

  block ^whole:
    call void @destroy(%object)
    call void @destroy_other(%object)
    return void

  block ^done:
    return void
}

function @release_all_checked(%owners : ptr, %count : i64) -> void {
  block ^entry:
    %any = cmp ne i64 %count, 0
    branch %any, ^head, ^done

  block ^head:
    %at = phi i64 [^entry: 0, ^head: %next]
    %owner = index inbounds ptr %owners, %at
    call void @release_checked(%owner)
    %next = binary add nowrap i64 %at, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^head, ^done

  block ^done:
    return void
}
