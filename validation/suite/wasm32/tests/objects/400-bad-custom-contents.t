target wasm32 1

# A custom section holds bytes: no part of it can be an address.
global @value : i32 = 1
global @table : ptr [storage=metadata, section=table, binding=internal, object_root=yes] = addr @value
function @observe() -> i32 {
  block ^entry:
    %value = load i32 @value
    return i32 %value
}
