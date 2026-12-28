# A section may have any name. One that is not a word is written in quotes.
global @payload : i64 [section="{\"key\": \"a-b, c\"}"] = 7
global @number : i64 [section=".9"] = 1
global @plain : i64 [section=".plain_9"] = 2

function @part() -> i64 [section="bad$name"] {
  block ^entry:
    %payload = load i64 @payload
    return i64 %payload
}
function @main() -> i64 [role=entry] {
  block ^entry:
    %payload = call i64 @part()
    %number = load i64 @number
    %plain = load i64 @plain
    %sum = binary add i64 %number, %plain
    %all = binary add i64 %sum, %payload
    return i64 %all
}
