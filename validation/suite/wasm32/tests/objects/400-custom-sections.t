target wasm32 1

# A metadata global is a part of the custom section that it names. The parts of
# one name are one section, in the order of the definitions and the objects.
# No memory holds them. In quotes a custom section may have any name. One
# without contents is left out.
global @first [storage=metadata, section=notes, binding=internal, object_root=yes] = {
  i8 111
  i8 110
  i8 101
  i8 10
}
global @number : i32 [storage=metadata, section="any name:1.0", binding=internal, object_root=yes] = 825307441
global @second : obj<4x1> [storage=metadata, section=notes, binding=internal, object_root=yes] = {
  i8 116
  i8 119
  i8 111
  i8 10
}
global @zeros : obj<3x1> [storage=metadata, section=zeros, binding=internal, object_root=yes] = {
  zero 3
}
global @nothing [storage=metadata, section=empty, binding=internal, object_root=yes] = {
}
global @kept : i32 [section=notes] = 7
function @observe() -> i32 {
  block ^entry:
    %kept = load i32 @kept
    return i32 %kept
}
