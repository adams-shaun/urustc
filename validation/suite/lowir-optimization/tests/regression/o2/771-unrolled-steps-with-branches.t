function @first_free(%row : ptr, %limit : u32) -> u32 [binding=internal] {
  block ^entry:
    jump ^head

  block ^head:
    %at = phi i64 [^entry: 0, ^next: %step]
    %slot = index inbounds u32 %row, %at
    %seen = load u32 %slot
    %small = cmp ult u32 %seen, %limit
    branch %small, ^kind, ^next

  block ^kind:
    %flags = index inbounds u32 %row, 64
    %flag = index inbounds u32 %flags, %at
    %used = load u32 %flag
    %turned = binary xor u32 %used, %seen
    %scaled = binary mul u32 %turned, %limit
    %high = binary ushr u32 %scaled, 7
    %mixed = binary add u32 %high, %used
    store u32 %mixed, %slot
    %free = cmp eq u32 %mixed, %limit
    branch %free, ^found, ^next

  block ^next:
    %step = binary add nowrap i64 %at, 1
    %more = cmp ult i64 %step, 8
    branch %more, ^head, ^none

  block ^found:
    %which = convert trunc u32 i64 %at
    return u32 %which

  block ^none:
    return u32 8
}

function @add_steps(%row : ptr, %factor : u32) -> void [binding=internal] {
  block ^entry:
    jump ^head

  block ^head:
    %at = phi i64 [^entry: 0, ^head: %step]
    %slot = index inbounds u32 %row, %at
    %seen = load u32 %slot
    %scaled = binary mul u32 %seen, %factor
    %mixed = binary xor u32 %scaled, %seen
    store u32 %mixed, %slot
    %step = binary add nowrap i64 %at, 1
    %more = cmp ult i64 %step, 8
    branch %more, ^head, ^done

  block ^done:
    return void
}

function @search_0(%row : ptr, %limit : u32) -> u32 {
  block ^entry:
    %found = call u32 @first_free(%row, %limit)
    %mixed = binary xor u32 %found, 3
    return u32 %mixed
}

function @search_1(%row : ptr, %limit : u32) -> u32 {
  block ^entry:
    %found = call u32 @first_free(%row, %limit)
    %mixed = binary xor u32 %found, 4
    return u32 %mixed
}

function @search_2(%row : ptr, %limit : u32) -> u32 {
  block ^entry:
    %found = call u32 @first_free(%row, %limit)
    %mixed = binary xor u32 %found, 5
    return u32 %mixed
}

function @search_3(%row : ptr, %limit : u32) -> u32 {
  block ^entry:
    %found = call u32 @first_free(%row, %limit)
    %mixed = binary xor u32 %found, 6
    return u32 %mixed
}

function @search_4(%row : ptr, %limit : u32) -> u32 {
  block ^entry:
    %found = call u32 @first_free(%row, %limit)
    %mixed = binary xor u32 %found, 7
    return u32 %mixed
}

function @search_5(%row : ptr, %limit : u32) -> u32 {
  block ^entry:
    %found = call u32 @first_free(%row, %limit)
    %mixed = binary xor u32 %found, 8
    return u32 %mixed
}

function @change(%row : ptr, %factor : u32) -> void {
  block ^entry:
    call void @add_steps(%row, %factor)
    return void
}

function @change_next(%row : ptr, %factor : u32) -> void {
  block ^entry:
    %next = index inbounds u32 %row, 8
    call void @add_steps(%next, %factor)
    return void
}
