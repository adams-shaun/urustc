declare function @next(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=24]) -> void

function @unwrap(%list : ptr, %line : u32, %column : u32) -> i64 {
  slot $found : obj<24x4>
  slot $result : obj<32x4>
  slot $error : obj<24x4>

  block ^entry:
    %f = addr $found
    call void @next(%f)
    %tag = load u32 $found
    %failed = cmp ne u32 %tag, 32
    %r = addr $result
    %inner = index inbounds i8 %r, 4
    %r24 = index inbounds i8 %r, 24
    branch %failed, ^error, ^end

  block ^end:
    store u32 32, %r
    %low = convert zext i64 u32 %line
    %wide = convert zext i64 u32 %column
    %high = binary shl i64 %wide, 32
    %place = binary or i64 %low, %high
    store i64 %place, %r24
    jump ^done

  block ^error:
    store u32 36, %r
    copyobj 24x4 $found, %inner
    jump ^done

  block ^done:
    %kind = load u32 %r
    %is_error = cmp eq u32 %kind, 36
    branch %is_error, ^take, ^leave

  block ^take:
    copyobj 24x4 %inner, $error
    copyobj 24x4 $error, %list
    return i64 0

  block ^leave:
    %where = load i64 %r24
    return i64 %where
}

function @wrap(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=32], %line : u32, %column : u32) -> void {
  slot $found : obj<24x4>
  slot $result : obj<32x4>

  block ^entry:
    %f = addr $found
    call void @next(%f)
    %tag = load u32 $found
    %failed = cmp ne u32 %tag, 32
    %r = addr $result
    branch %failed, ^error, ^end

  block ^end:
    store u32 32, %r
    %r4 = index inbounds i8 %r, 4
    store u32 0, %r4
    %r8 = index inbounds i8 %r, 8
    store i64 0, %r8
    %r16 = index inbounds i8 %r, 16
    store i64 0, %r16
    %low = convert zext i64 u32 %line
    %wide = convert zext i64 u32 %column
    %high = binary shl i64 %wide, 32
    %place = binary or i64 %low, %high
    %r24 = index inbounds i8 %r, 24
    store i64 %place, %r24
    jump ^done

  block ^error:
    store u32 36, %r
    %inner = index inbounds i8 %r, 4
    copyobj 24x4 $found, %inner
    jump ^done

  block ^done:
    copyobj 32x4 $result, %out
    return void
}
