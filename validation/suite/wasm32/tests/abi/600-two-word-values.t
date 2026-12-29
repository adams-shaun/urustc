target wasm32 1
function @apart(%pair : i64 [shape=u32x2], %extra : u32) -> u32 {
  block ^entry:
    %low = convert trunc u32 i64 %pair
    %shifted = binary ushr i64 %pair, 32
    %high = convert trunc u32 i64 %shifted
    %product = binary mul u32 %high, 10
    %some = binary add u32 %product, %low
    %out = binary add u32 %some, %extra
    return u32 %out
}
function @together(%low : u32, %high : u32) -> u32 {
  block ^entry:
    %l = convert zext i64 u32 %low
    %h = convert zext i64 u32 %high
    %upper = binary shl i64 %h, 32
    %pair = binary or i64 %l, %upper
    %out = call u32 @apart(%pair, 7)
    return u32 %out
}
function @forwarded(%pair : i64 [shape=u32x2]) -> u32 {
  block ^entry:
    %out = call u32 @apart(%pair, 1)
    return u32 %out
}
function @whole(%pair : i64 [shape=u32x2]) -> i64 {
  block ^entry:
    %out = binary mul i64 %pair, 3
    return i64 %out
}
function @constant() -> u32 {
  block ^entry:
    %out = call u32 @apart(12884901892, 0)
    return u32 %out
}
function @computed(%whole : i64) -> u32 {
  block ^entry:
    %more = binary add i64 %whole, 1
    %out = call u32 @apart(%more, 0)
    return u32 %out
}
function @plain(%whole : i64) -> i64 {
  block ^entry:
    return i64 %whole
}
function @through(%callee : ptr, %pair : i64 [shape=u32x2]) -> u32 {
  block ^entry:
    %out = call u32 %callee(%pair, 5) as (%a : i64 [shape=u32x2], %b : u32) -> u32
    return u32 %out
}
function @pointed(%low : u32, %high : u32) -> u32 {
  block ^entry:
    %callee = addr @apart
    %l = convert zext i64 u32 %low
    %h = convert zext i64 u32 %high
    %upper = binary shl i64 %h, 32
    %pair = binary or i64 %upper, %l
    %out = call u32 @through(%callee, %pair)
    return u32 %out
}
