# Bytes that nothing writes while the function runs, in a header and in the
# signature of an indirect call.
function @both(%list : ptr [alias=readonly, object_bytes=16], %to : ptr) -> i64 {
  block ^entry:
    %count = load i64 %list
    store i64 %count, %to
    %field = index i64 %list, 1
    %next = load i64 %field
    return i64 %next
}

function @main(%fn : ptr, %list : ptr [alias=readonly, object_bytes=16], %to : ptr) -> i64 {
  block ^entry:
    %next = call i64 %fn(%list, %to) as (%arg0 : ptr [alias=readonly, object_bytes=16], %arg1 : ptr) -> i64
    return i64 %next
}
