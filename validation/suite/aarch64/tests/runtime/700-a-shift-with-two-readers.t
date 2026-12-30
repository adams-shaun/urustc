function @two_sums(%n : i64, %p : i64) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %few = cmp ne i64 %p, 0
    %part = binary ushr i64 %few, 2
    %scaled = binary mul i64 %n, 31
    %first = binary add i64 %part, %scaled
    %again = binary mul i64 %first, 31
    %low = convert trunc i8 i64 %part
    %byte = copy u8 %low
    %wide = convert zext i64 u8 %byte
    %second = binary add i64 %again, %wide
    %result = binary mul i64 %second, 31
    return i64 %result
}
