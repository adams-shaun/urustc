# Each slot holds one 32-bit address. A wide store must put the same
# address in both halves of the word, even when bit 31 is set.
target wasm32 1

function @fill(%first : ptr, %end : ptr, %value : ptr) -> void {
  block ^entry:
    jump ^test
  block ^test:
    %slot = phi ptr [^entry: %first, ^write: %next]
    %done = cmp eq ptr %slot, %end
    branch %done, ^exit, ^write
  block ^write:
    store ptr %value, %slot
    %next = index ptr %slot, 1
    jump ^test
  block ^exit:
    return void
}
