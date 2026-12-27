# A structure of two floats is passed on in one 64-bit word. Its bits are never
# used as an integer.
function @sum(%points : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %n = phi i64 [^entry: 0, ^round: %up]
    %total = phi i64 [^entry: 4575657222473777152, ^round: %more]
    %at = index i64 %points, %n
    %point = load i64 %at
    %x_bits = convert trunc u32 i64 %point
    %y_part = binary ushr i64 %point, 32
    %y_bits = convert trunc u32 i64 %y_part
    %x = copy f32 %x_bits
    %y = copy f32 %y_bits
    %tx_bits = convert trunc u32 i64 %total
    %ty_part = binary ushr i64 %total, 32
    %ty_bits = convert trunc u32 i64 %ty_part
    %tx = copy f32 %tx_bits
    %ty = copy f32 %ty_bits
    %sx = binary mul f32 %tx, %x
    %sy = binary add f32 %ty, %y
    %sx_bits = copy u32 %sx
    %sy_bits = copy u32 %sy
    %low = convert zext i64 u32 %sx_bits
    %high = convert zext i64 u32 %sy_bits
    %high_up = binary shl i64 %high, 32
    %more = binary or i64 %low, %high_up
    %up = binary add i64 %n, 1
    %again = cmp ult i64 %up, %count
    branch %again, ^round, ^done

  block ^done:
    return i64 %more
}

function @scale(%point : ptr, %by : f32) -> void [no_inline=yes] {
  block ^entry:
    %pair = load i64 %point
    %x_bits = convert trunc u32 i64 %pair
    %y_part = binary ushr i64 %pair, 32
    %y_bits = convert trunc u32 i64 %y_part
    %x = copy f32 %x_bits
    %y = copy f32 %y_bits
    %sx = binary mul f32 %x, %by
    %sy = binary mul f32 %y, %by
    %sx_bits = copy u32 %sx
    %sy_bits = copy u32 %sy
    %low = convert zext i64 u32 %sx_bits
    %high = convert zext i64 u32 %sy_bits
    %high_up = binary shl i64 %high, 32
    %new = binary or i64 %low, %high_up
    store i64 %new, %point
    return void
}

# Controls: this word is the result too, and that store has to be one store.
function @scale_first(%point : ptr, %by : f32) -> i64 [no_inline=yes] {
  block ^entry:
    %pair = load i64 %point
    %x_bits = convert trunc u32 i64 %pair
    %x = copy f32 %x_bits
    %sx = binary mul f32 %x, %by
    %sx_bits = copy u32 %sx
    %low = convert zext i64 u32 %sx_bits
    %high = binary and i64 %pair, -4294967296
    %new = binary or i64 %low, %high
    store i64 %new, %point
    return i64 %pair
}

function @tell(%to : ptr, %x : f32, %y : f32) -> void [no_inline=yes] {
  block ^entry:
    %x_bits = copy u32 %x
    %y_bits = copy u32 %y
    %low = convert zext i64 u32 %x_bits
    %high = convert zext i64 u32 %y_bits
    %high_up = binary shl i64 %high, 32
    %new = binary or i64 %low, %high_up
    store volatile i64 %new, %to
    return void
}

function @main() -> i32 [role=entry] {
  slot $points : obj<24x8>
  block ^entry:
    %first = addr $points
    call void @tell(%first, 2f, 3f)
    %second = index i64 %first, 1
    call void @tell(%second, 4f, 0.5f)
    %third = index i64 %first, 2
    call void @tell(%third, 1f, -1f)
    call void @scale(%second, 2f)
    %before = call i64 @scale_first(%third, 3f)
    %a = cmp ne i64 %before, -4647714814380998656
    %sum = call i64 @sum(%first, 3)
    # 1 * 2 * 8 * 3 = 48 and 1 + 3 + 1 - 1 = 4.
    %b = cmp ne i64 %sum, 4647714816557842432
    %wrong = binary or i64 %a, %b
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
