# Code, constants and variables can state one section name. The sections of an
# object with this name have different flags.
global @count : i32 [section=.shared] = 5
global @step : i32 [section=.shared, storage=readonly] = 7

function @advance(%value : i32) -> i32 [section=.shared] {
  block ^entry:
    %count = load i32 @count
    %next = binary add i32 %count, 1
    store i32 %next, @count
    %step = load i32 @step
    %sum = binary add i32 %value, %step
    return i32 %sum
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %first = call i32 @advance(1)
    %second = call i32 @advance(%first)
    %count = load i32 @count
    %all = binary add i32 %second, %count
    return i32 %all
}
