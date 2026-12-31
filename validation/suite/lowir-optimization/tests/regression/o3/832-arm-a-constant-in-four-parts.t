# Arm64 builds a number of 64 bits from up to four parts. If one use of it lies on
# every way to another one, the first one leaves it in a register.
target aarch64 1

function @hash_two(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary mul i64 %x, -1065810590584100411
    %b = binary xor i64 %a, %y
    %c = binary mul i64 %b, -1065810590584100411
    return i64 %c
}
# Neither way passes the use on the other one, and no register is free of charge.
function @hash_one(%x : i64, %which : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %t = cmp eq i64 %which, 0
    branch %t, ^low, ^high

  block ^low:
    %a = binary mul i64 %x, -1065810590584100411
    return i64 %a

  block ^high:
    %s = binary ushr i64 %x, 32
    %b = binary mul i64 %s, -1065810590584100411
    %c = binary add i64 %b, %which
    return i64 %c
}
# A call may change the register, and to keep one costs as much as the constant.
function @around_a_call(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary mul i64 %x, -1065810590584100411
    %b = call i64 @hash_two(%a, 1)
    %c = binary mul i64 %b, -1065810590584100411
    return i64 %c
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @hash_two(1, -1065810590584100412)
    %b = call i64 @hash_one(2, 0)
    %c = call i64 @hash_one(4294967296, 5)
    %d = call i64 @around_a_call(0)
    %a_ok = cmp eq i64 %a, -1065810590584100411
    %b_ok = cmp eq i64 %b, -2131621181168200822
    %c_ok = cmp eq i64 %c, -1065810590584100406
    %d_no = cmp ne i64 %d, 0
    %ab = binary and i1 %a_ok, %b_ok
    %cd = binary and i1 %c_ok, %d_no
    %all = binary and i1 %ab, %cd
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
