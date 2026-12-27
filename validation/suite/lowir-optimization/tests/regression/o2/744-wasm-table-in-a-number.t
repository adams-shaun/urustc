# The two halves of a trait object went through a pair of numbers. An address
# has 32 bits on this target, and so has a number that holds all of it. The
# copy back gives the same address, the table is a constant, and `apply` can
# call `double` itself instead of what it loads.
target wasm32 1

global @table : obj<16x4> [storage=readonly, binding=internal] = {
  zero 4
  u32 4
  u32 4
  ptr addr @double
}

function @double(%object : ptr, %n : u32) -> u32 [binding=internal, no_inline=yes] {
  block ^entry:
    %factor = load u32 %object
    %product = binary mul u32 %factor, %n
    return u32 %product
}

function @apply(%object : ptr, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %table = addr @table
    %data_bits = copy u32 %object
    %table_bits = copy u32 %table
    %data = copy ptr %data_bits
    %methods = copy ptr %table_bits
    %slot = index u8 %methods, 12
    %method = load ptr %slot
    %result = call u32 %method(%data, %n) as (%arg0 : ptr, %arg1 : u32) -> u32
    return u32 %result
}

# A control: a number with other bits in it is another address.
function @apply_next(%object : ptr, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %table = addr @table
    %table_bits = copy u32 %table
    %next_bits = binary add u32 %table_bits, %n
    %methods = copy ptr %next_bits
    %slot = index u8 %methods, 12
    %method = load ptr %slot
    %result = call u32 %method(%object, %n) as (%arg0 : ptr, %arg1 : u32) -> u32
    return u32 %result
}
