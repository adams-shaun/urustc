# `next` stands for a slot of a table: the address of a function, or null for
# an empty slot. The address of a symbol that some other object defines is not
# null, so a test of the word only asks which way it came.
declare function @first() -> i32
declare function @perhaps() -> i32 [binding=weak]
declare global @words

function @called(%slot : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %filled = cmp ult i64 %slot, 4
    branch %filled, ^some, ^join

  block ^some:
    %code = addr @first
    jump ^join

  block ^join:
    %next = phi ptr [^entry: 0, ^some: %code]
    %is = cmp ne ptr %next, 0
    branch %is, ^call, ^none

  block ^call:
    %result = call i32 %next() as () -> i32
    return i32 %result

  block ^none:
    return i32 0
}

function @has_words() -> i64 [no_inline=yes] {
  block ^entry:
    %at = addr @words
    %is = cmp ne ptr %at, 0
    return i64 %is
}

# A control: a weak symbol without a definition is null.
function @called_if_there(%unused : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %code = addr @perhaps
    %is = cmp ne ptr %code, 0
    branch %is, ^call, ^none

  block ^call:
    %result = call i32 %code() as () -> i32
    return i32 %result

  block ^none:
    return i32 0
}
