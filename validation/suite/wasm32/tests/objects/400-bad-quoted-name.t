target wasm32 1

# Only a custom section may have a name that needs quotes.
global @value : i32 [section="a b"] = 1
function @observe() -> i32 {
  block ^entry:
    %value = load i32 @value
    return i32 %value
}
