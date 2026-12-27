function @div_ceil(%n : i64, %by : i64) -> i64 [binding=internal] {
  block ^entry:
    %whole = binary udiv i64 %n, %by
    %rest = binary umod i64 %n, %by
    %some = cmp ugt i64 %rest, 0
    branch %some, ^more, ^done
  block ^more:
    %next = binary add i64 %whole, 1
    return i64 %next
  block ^done:
    return i64 %whole
}

function @class(%size : i64, %align : i64) -> i64 {
  block ^entry:
    %small = cmp ule i64 %size, 1024
    %low = cmp ule i64 %align, 16
    %both = binary and i1 %small, %low
    branch %both, ^in, ^out
  block ^in:
    %class = call i64 @div_ceil(%size, 16)
    return i64 %class
  block ^out:
    return i64 0
}

function @thirds(%n : i32) -> i64 {
  block ^entry:
    %wide = convert zext i64 i32 %n
    %rounded = call i64 @div_ceil(%wide, 3)
    return i64 %rounded
}

function @any(%n : i64) -> i64 {
  block ^entry:
    %rounded = call i64 @div_ceil(%n, 16)
    return i64 %rounded
}

function @either(%size : i64, %align : i64) -> i64 {
  block ^entry:
    %small = cmp ule i64 %size, 1024
    %low = cmp ule i64 %align, 16
    %one = binary or i1 %small, %low
    branch %one, ^in, ^out
  block ^in:
    %class = call i64 @div_ceil(%size, 16)
    return i64 %class
  block ^out:
    return i64 0
}

function @whole(%n : i64) -> i1 {
  block ^entry:
    %blocks = binary udiv i64 %n, 64
    %bytes = binary mul i64 %blocks, 64
    %whole = cmp eq i64 %bytes, %n
    return i1 %whole
}
