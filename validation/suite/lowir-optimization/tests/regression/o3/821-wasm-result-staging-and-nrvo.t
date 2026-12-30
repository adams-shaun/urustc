# Wasm32 -O3 forwards multi-use staging slots (as lowered from Rust `?`) across
# both Ok and Err arms, deletes the dead write-only staging slot, and applies
# exclusive_result NRVO even when the Ok arm writes a field after the copy and
# the Err arm writes the result directly.
target wasm32 1

function @produce(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32) -> void [no_inline=yes] {
  block ^entry:
    store u32 %x, %out
    return void
}

function @forward_env(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32, %cost : u32) -> void [no_inline=yes] {
  slot $res : obj<80x4>
  slot $stage : obj<80x4>
  slot $err_tmp : obj<16x4>
  block ^entry:
    %res_addr = addr $res
    call void @produce(%res_addr, %x)
    %tag = load u32 $res
    %ok = cmp ne u32 %tag, 2
    branch %ok, ^ok, ^err
  block ^err:
    store u32 2, $stage
    %res_err = index inbounds u8 %res_addr, 4
    %stage_addr = addr $stage
    %stage_err = index inbounds u8 %stage_addr, 4
    copyobj 16x4 %res_err, %stage_err
    copyobj 16x4 %stage_err, $err_tmp
    store u32 2, %out
    %out_err = index inbounds u8 %out, 4
    copyobj 16x4 $err_tmp, %out_err
    return void
  block ^ok:
    copyobj 80x4 $res, $stage
    copyobj 80x4 $stage, %out
    %out_cost = index inbounds u8 %out, 60
    store u32 %cost, %out_cost
    return void
}
