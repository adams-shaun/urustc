# A table of startup functions is a pointer, data items or an object that
# has them. Lower priorities run first, and a table in its order.
global @order : i32 = zero
global @one : ptr [section=.init_array.00400, storage=readonly] = addr @last
global @items [section=.init_array.00300, storage=readonly] = {
  ptr addr @third
}
global @table : obj<16x8> [section=.init_array.00200, storage=readonly] = {
  ptr addr @first
  ptr addr @second
}
function @note(%digit : i32) -> void {
  block ^entry:
    %before = load i32 @order
    %shifted = binary mul i32 %before, 10
    %after = binary add i32 %shifted, %digit
    store i32 %after, @order
    return void
}
function @first() -> void {
  block ^entry:
    call void @note(1)
    return void
}
function @second() -> void {
  block ^entry:
    call void @note(2)
    return void
}
function @third() -> void {
  block ^entry:
    call void @note(3)
    return void
}
function @last() -> void {
  block ^entry:
    call void @note(4)
    return void
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %order = load i32 @order
    %wrong = cmp ne i32 %order, 1234
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
