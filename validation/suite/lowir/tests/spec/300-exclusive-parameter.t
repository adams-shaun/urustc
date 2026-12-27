# A pointer to an object that nothing else reaches while the function runs, with
# and without the number of bytes that can be read.
function @bump(%count : ptr [alias=exclusive, object_bytes=8], %list : ptr) -> void {
  block ^entry:
    %from = load ptr %list
    store i64 7, %from
    %old = load i64 %count
    %new = binary add i64 %old, 1
    store i64 %new, %count
    return void
}

function @main(%fn : ptr, %count : ptr [alias=exclusive], %list : ptr) -> i64 {
  block ^entry:
    call void %fn(%count, %list) as (%arg0 : ptr [alias=exclusive], %arg1 : ptr) -> void
    return i64 0
}
