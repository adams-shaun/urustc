target wasm32 1

# A section of the linear memory may have a name that needs quotes too.
global @value : i32 [section="a b"] = 1
function @observe() -> i32 {
  block ^entry:
    %value = load i32 @value
    return i32 %value
}
