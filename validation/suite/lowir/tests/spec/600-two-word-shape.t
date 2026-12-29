target wasi 1
declare function @take(%text : i64 [shape=u32x2], %limit : u32, %whole : i64) -> u32
function @pass(%text : i64 [shape=u32x2], %limit : u32) -> u32 {
  block ^entry:
    %out = call u32 @take(%text, %limit, 5)
    return u32 %out
}
