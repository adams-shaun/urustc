# A hash turns a word in every round: two shifts and an `or`, which are one
# rotate instruction. `@mix` has 14 rounds, and with three instructions for each
# rotate it looks too large to go inline into four calls.
function @mix(%a0 : i64, %b0 : i64, %key : i64) -> i64 {
  block ^entry:
    %a1 = binary add i64 %a0, %b0
    %up1 = binary shl i64 %b0, 13
    %down1 = binary ushr i64 %b0, 51
    %turned1 = binary or i64 %up1, %down1
    %b1 = binary xor i64 %turned1, %a1
    %a2 = binary add i64 %a1, %b1
    %up2 = binary shl i64 %b1, 14
    %down2 = binary ushr i64 %b1, 50
    %turned2 = binary or i64 %up2, %down2
    %b2 = binary xor i64 %turned2, %a2
    %a3 = binary add i64 %a2, %b2
    %up3 = binary shl i64 %b2, 15
    %down3 = binary ushr i64 %b2, 49
    %turned3 = binary or i64 %up3, %down3
    %b3 = binary xor i64 %turned3, %a3
    %a4 = binary add i64 %a3, %b3
    %up4 = binary shl i64 %b3, 16
    %down4 = binary ushr i64 %b3, 48
    %turned4 = binary or i64 %up4, %down4
    %b4 = binary xor i64 %turned4, %a4
    %a5 = binary add i64 %a4, %b4
    %up5 = binary shl i64 %b4, 17
    %down5 = binary ushr i64 %b4, 47
    %turned5 = binary or i64 %up5, %down5
    %b5 = binary xor i64 %turned5, %a5
    %a6 = binary add i64 %a5, %b5
    %up6 = binary shl i64 %b5, 18
    %down6 = binary ushr i64 %b5, 46
    %turned6 = binary or i64 %up6, %down6
    %b6 = binary xor i64 %turned6, %a6
    %a7 = binary add i64 %a6, %b6
    %up7 = binary shl i64 %b6, 19
    %down7 = binary ushr i64 %b6, 45
    %turned7 = binary or i64 %up7, %down7
    %b7 = binary xor i64 %turned7, %a7
    %a8 = binary add i64 %a7, %b7
    %up8 = binary shl i64 %b7, 20
    %down8 = binary ushr i64 %b7, 44
    %turned8 = binary or i64 %up8, %down8
    %b8 = binary xor i64 %turned8, %a8
    %a9 = binary add i64 %a8, %b8
    %up9 = binary shl i64 %b8, 21
    %down9 = binary ushr i64 %b8, 43
    %turned9 = binary or i64 %up9, %down9
    %b9 = binary xor i64 %turned9, %a9
    %a10 = binary add i64 %a9, %b9
    %up10 = binary shl i64 %b9, 22
    %down10 = binary ushr i64 %b9, 42
    %turned10 = binary or i64 %up10, %down10
    %b10 = binary xor i64 %turned10, %a10
    %a11 = binary add i64 %a10, %b10
    %up11 = binary shl i64 %b10, 23
    %down11 = binary ushr i64 %b10, 41
    %turned11 = binary or i64 %up11, %down11
    %b11 = binary xor i64 %turned11, %a11
    %a12 = binary add i64 %a11, %b11
    %up12 = binary shl i64 %b11, 24
    %down12 = binary ushr i64 %b11, 40
    %turned12 = binary or i64 %up12, %down12
    %b12 = binary xor i64 %turned12, %a12
    %a13 = binary add i64 %a12, %b12
    %up13 = binary shl i64 %b12, 25
    %down13 = binary ushr i64 %b12, 39
    %turned13 = binary or i64 %up13, %down13
    %b13 = binary xor i64 %turned13, %a13
    %a14 = binary add i64 %a13, %b13
    %up14 = binary shl i64 %b13, 26
    %down14 = binary ushr i64 %b13, 38
    %turned14 = binary or i64 %up14, %down14
    %b14 = binary xor i64 %turned14, %a14
    %end = binary add i64 %b14, %key
    return i64 %end
}

function @hash_five(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %first = call i64 @mix(%x, %y, 5)
    %second = call i64 @mix(%first, %x, %y)
    return i64 %second
}

function @hash_six(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %first = call i64 @mix(%x, %y, 6)
    %second = call i64 @mix(%first, %x, %y)
    return i64 %second
}

# A control: one bit is missing between the shifts, so they are no rotate.
function @mix_apart(%a0 : i64, %b0 : i64, %key : i64) -> i64 {
  block ^entry:
    %a1 = binary add i64 %a0, %b0
    %up1 = binary shl i64 %b0, 13
    %down1 = binary ushr i64 %b0, 50
    %turned1 = binary or i64 %up1, %down1
    %b1 = binary xor i64 %turned1, %a1
    %a2 = binary add i64 %a1, %b1
    %up2 = binary shl i64 %b1, 14
    %down2 = binary ushr i64 %b1, 49
    %turned2 = binary or i64 %up2, %down2
    %b2 = binary xor i64 %turned2, %a2
    %a3 = binary add i64 %a2, %b2
    %up3 = binary shl i64 %b2, 15
    %down3 = binary ushr i64 %b2, 48
    %turned3 = binary or i64 %up3, %down3
    %b3 = binary xor i64 %turned3, %a3
    %a4 = binary add i64 %a3, %b3
    %up4 = binary shl i64 %b3, 16
    %down4 = binary ushr i64 %b3, 47
    %turned4 = binary or i64 %up4, %down4
    %b4 = binary xor i64 %turned4, %a4
    %a5 = binary add i64 %a4, %b4
    %up5 = binary shl i64 %b4, 17
    %down5 = binary ushr i64 %b4, 46
    %turned5 = binary or i64 %up5, %down5
    %b5 = binary xor i64 %turned5, %a5
    %a6 = binary add i64 %a5, %b5
    %up6 = binary shl i64 %b5, 18
    %down6 = binary ushr i64 %b5, 45
    %turned6 = binary or i64 %up6, %down6
    %b6 = binary xor i64 %turned6, %a6
    %a7 = binary add i64 %a6, %b6
    %up7 = binary shl i64 %b6, 19
    %down7 = binary ushr i64 %b6, 44
    %turned7 = binary or i64 %up7, %down7
    %b7 = binary xor i64 %turned7, %a7
    %a8 = binary add i64 %a7, %b7
    %up8 = binary shl i64 %b7, 20
    %down8 = binary ushr i64 %b7, 43
    %turned8 = binary or i64 %up8, %down8
    %b8 = binary xor i64 %turned8, %a8
    %a9 = binary add i64 %a8, %b8
    %up9 = binary shl i64 %b8, 21
    %down9 = binary ushr i64 %b8, 42
    %turned9 = binary or i64 %up9, %down9
    %b9 = binary xor i64 %turned9, %a9
    %a10 = binary add i64 %a9, %b9
    %up10 = binary shl i64 %b9, 22
    %down10 = binary ushr i64 %b9, 41
    %turned10 = binary or i64 %up10, %down10
    %b10 = binary xor i64 %turned10, %a10
    %a11 = binary add i64 %a10, %b10
    %up11 = binary shl i64 %b10, 23
    %down11 = binary ushr i64 %b10, 40
    %turned11 = binary or i64 %up11, %down11
    %b11 = binary xor i64 %turned11, %a11
    %a12 = binary add i64 %a11, %b11
    %up12 = binary shl i64 %b11, 24
    %down12 = binary ushr i64 %b11, 39
    %turned12 = binary or i64 %up12, %down12
    %b12 = binary xor i64 %turned12, %a12
    %a13 = binary add i64 %a12, %b12
    %up13 = binary shl i64 %b12, 25
    %down13 = binary ushr i64 %b12, 38
    %turned13 = binary or i64 %up13, %down13
    %b13 = binary xor i64 %turned13, %a13
    %a14 = binary add i64 %a13, %b13
    %up14 = binary shl i64 %b13, 26
    %down14 = binary ushr i64 %b13, 37
    %turned14 = binary or i64 %up14, %down14
    %b14 = binary xor i64 %turned14, %a14
    %end = binary add i64 %b14, %key
    return i64 %end
}

function @apart_five(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %first = call i64 @mix_apart(%x, %y, 5)
    %second = call i64 @mix_apart(%first, %x, %y)
    return i64 %second
}

function @apart_six(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %first = call i64 @mix_apart(%x, %y, 6)
    %second = call i64 @mix_apart(%first, %x, %y)
    return i64 %second
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @hash_five(1, 2)
    %b = call i64 @hash_six(3, 4)
    %c = call i64 @apart_five(1, 2)
    %d = call i64 @apart_six(3, 4)
    %wa = cmp ne i64 %a, -8428918922394748697
    %wb = cmp ne i64 %b, -3501237438242720855
    %wc = cmp ne i64 %c, -3290051139335627799
    %wd = cmp ne i64 %d, 3709415008803284412
    %ab = binary or i64 %wa, %wb
    %cd = binary or i64 %wc, %wd
    %wrong = binary or i64 %ab, %cd
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
