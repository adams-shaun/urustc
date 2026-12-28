# A load and a parameter can state that their integer is less than a number,
# read as an unsigned number. The limit is a fact about the value only.
global @kinds = {
  i8 3
  i8 0
  i8 200
  i8 1
}
global @word : i64 = -2

function @name(%kind : u8 [below=4], %wide : i64 [below=9223372036854775809]) -> i32 {
  block ^entry:
    %k = convert zext i32 u8 %kind
    %w = convert trunc i32 i64 %wide
    %r = binary add i32 %k, %w
    return i32 %r
}

function @main() -> i32 {
  block ^entry:
    %p = addr @kinds
    %a = load below 4 u8 %p
    %q = index i8 %p, 2
    %b = load typed below 201 i8 %q
    %w = load below 18446744073709551615 i64 @word
    %v = load volatile below 4 u8 %p
    %same = cmp eq u8 %a, %v
    %n = call i32 @name(%a, 5)
    %x = convert zext i32 i8 %b
    %y = convert trunc i32 i64 %w
    %s = binary add i32 %n, %x
    %t = binary add i32 %s, %y
    %u = convert zext i32 i1 %same
    %z = binary add i32 %t, %u
    %wrong = cmp ne i32 %z, 207
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
