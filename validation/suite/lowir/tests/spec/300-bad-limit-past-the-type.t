# Every value of the type is less than this limit.
function @main() -> i32 {
  slot $b : i8
  block ^entry:
    store i8 1, $b
    %v = load below 256 u8 $b
    %r = convert zext i32 u8 %v
    return i32 %r
}
