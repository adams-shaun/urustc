target wasm32 1

# The name of a custom section can be empty. LowIR states no section then.
global @unnamed : i32 [storage=metadata, binding=internal, object_root=yes] = 825307441
global @named : i32 [storage=metadata, section=notes, binding=internal, object_root=yes] = 842150450
function @observe() -> i32 {
  block ^entry:
    return i32 1
}
