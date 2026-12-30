function @low_bytes(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 71777214294589695
    %all = vector punpcklqdq %low, %low
    %r = vector pand %a, %all
    store v128 %r, %o
    return void
}
function @same_byte(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 506381209866536711
    %all = vector pshufd %low, 68
    %r = vector paddb %a, %all
    store v128 %r, %o
    return void
}
function @one_byte_of_two(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi32 4608
    %four = vector pshuflw %low, 0
    %all = vector pshufd %four, 0
    %r = vector paddw %a, %all
    store v128 %r, %o
    return void
}
function @one_byte_of_four(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi32 1179648
    %all = vector pshufd %low, 0
    %r = vector paddd %a, %all
    store v128 %r, %o
    return void
}
function @ones_around_a_byte(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi32 -5
    %all = vector pshufd %low, 0
    %r = vector paddd %a, %all
    store v128 %r, %o
    return void
}
function @four_known_lanes(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %l0 = vector fromi32 40
    %l1 = vector fromi32 40
    %l2 = vector fromi32 40
    %l3 = vector fromi32 40
    %l01 = vector punpckldq %l0, %l1
    %l23 = vector punpckldq %l2, %l3
    %all = vector punpcklqdq %l01, %l23
    %r = vector paddd %a, %all
    store v128 %r, %o
    return void
}
function @wide_number(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi32 1000
    %four = vector pshuflw %low, 0
    %all = vector pshufd %four, 0
    %r = vector paddw %a, %all
    store v128 %r, %o
    return void
}
function @any_number(%o : ptr, %p : ptr, %n : i32) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi32 %n
    %four = vector pshuflw %low, 0
    %all = vector pshufd %four, 0
    %r = vector paddw %a, %all
    store v128 %r, %o
    return void
}
function @two_halves(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 65280
    %high = vector fromi64 3
    %all = vector punpcklqdq %low, %high
    %r = vector paddq %a, %all
    store v128 %r, %o
    return void
}
function @half_empty(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 65280
    %r = vector paddq %a, %low
    store v128 %r, %o
    return void
}
