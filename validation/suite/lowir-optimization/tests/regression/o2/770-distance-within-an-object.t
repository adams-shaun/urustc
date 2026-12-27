function @place(%table : ptr, %nth : i64) -> i64 {
  block ^entry:
    %back = binary sub i64 0, %nth
    %bytes = binary mul nowrap i64 %back, 16
    %entry = index inbounds i8 %table, %bytes
    %distance = binary sub ptr %table, %entry
    %place = binary shr exact i64 %distance, 4
    return i64 %place
}

function @behind(%table : ptr, %nth : i64) -> i64 {
  block ^entry:
    %entry = index inbounds i64 %table, %nth
    %next = index inbounds i64 %entry, 1
    %distance = binary sub ptr %next, %table
    %place = binary shr exact i64 %distance, 3
    return i64 %place
}

function @anywhere(%table : ptr, %nth : i64) -> i64 {
  block ^entry:
    %entry = index i64 %table, %nth
    %distance = binary sub ptr %entry, %table
    %place = binary shr exact i64 %distance, 3
    return i64 %place
}

function @wrapped(%table : ptr, %nth : i64) -> i64 {
  block ^entry:
    %back = binary sub i64 0, %nth
    %bytes = binary mul i64 %back, 16
    %entry = index inbounds i8 %table, %bytes
    %distance = binary sub ptr %table, %entry
    %place = binary shr exact i64 %distance, 4
    return i64 %place
}
