# Two atomic operations that differ only in their memory order are different
# operations. Blocks that end in them are no duplicates.

# Other threads read what this one wrote before it sets the flag. They need the
# order of the second store.
function @announce(%flag : ptr, %alone : i1) -> void {
  block ^entry:
    branch %alone, ^quiet, ^shared
  block ^quiet:
    atomic_store i32 1, %flag, 0
    jump ^done
  block ^shared:
    atomic_store i32 1, %flag, 5
    jump ^done
  block ^done:
    return void
}

function @look(%flag : ptr, %alone : i1) -> i32 {
  block ^entry:
    branch %alone, ^quiet, ^shared
  block ^quiet:
    %first = atomic_load i32 %flag, 0
    return i32 %first
  block ^shared:
    %second = atomic_load i32 %flag, 2
    return i32 %second
}

function @count(%total : ptr, %alone : i1) -> void {
  block ^entry:
    branch %alone, ^quiet, ^shared
  block ^quiet:
    %few = atomic_add_fetch i32 %total, 1, 0
    jump ^done
  block ^shared:
    %more = atomic_add_fetch i32 %total, 1, 4
    jump ^done
  block ^done:
    return void
}

# One order is one operation.
function @same(%flag : ptr, %alone : i1) -> void {
  block ^entry:
    branch %alone, ^left, ^right
  block ^left:
    atomic_store i32 1, %flag, 3
    jump ^done
  block ^right:
    atomic_store i32 1, %flag, 3
    jump ^done
  block ^done:
    return void
}
