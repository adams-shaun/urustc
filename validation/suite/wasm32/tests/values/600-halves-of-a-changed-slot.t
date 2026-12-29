target wasm32 1
function @turned(%x : u32) -> u32 {
  slot $x : u32
  block ^entry:
    store u32 %x, $x
    %left = binary shl u32 $x, 5
    %right = binary ushr u32 $x, 27
    store u32 0, $x
    %out = binary or u32 %left, %right
    return u32 %out
}
function @apart(%pair : i64 [shape=u32x2]) -> u32 {
  block ^entry:
    %low = convert trunc u32 i64 %pair
    return u32 %low
}
function @passed(%x : u32) -> u32 {
  slot $x : u32
  block ^entry:
    store u32 %x, $x
    %pair = convert zext i64 u32 $x
    store u32 0, $x
    %out = call u32 @apart(%pair)
    return u32 %out
}
