function @even_bytes(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 1012195045828461056
    %high = vector fromi64 9259542123273814144
    %control = vector punpcklqdq %low, %high
    %r = vector pshufb %a, %control
    store v128 %r, %o
    return void
}
function @ignored_bits(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 1012195045828461072
    %high = vector fromi64 9259542123273814144
    %control = vector punpcklqdq %low, %high
    %r = vector pshufb %a, %control
    store v128 %r, %o
    return void
}
function @ignored_above(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %low = vector fromi64 9259542123273814144
    %high = vector fromi64 9187201950435737471
    %control = vector punpcklqdq %low, %high
    %r = vector pshufb %a, %control
    store v128 %r, %o
    return void
}
