target wasm32 1

# A custom section is not part of the memory, so nothing can refer to it.
global @text : i32 [storage=metadata, section=text, binding=internal, object_root=yes] = 1
function @observe() -> i32 {
  block ^entry:
    %value = load i32 @text
    return i32 %value
}
