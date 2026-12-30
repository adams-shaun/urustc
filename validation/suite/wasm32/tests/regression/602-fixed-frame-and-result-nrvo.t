target wasm32 1

# Multi-use staging slots (such as Rust `Try::branch` across Ok/Err arms)
# coalesce directly to the producer slot, and deferred Result field updates
# share the caller's exclusive_result slot with zero bulk copies and no frame.

function @produce(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=80], %x : u32) -> void [no_inline=yes] {
  block ^entry:
    %is_err = cmp eq u32 %x, 0
    branch %is_err, ^err, ^ok
  block ^err:
    store u32 2, %out
    %e1 = index inbounds u8 %out, 4
    store u32 99, %e1
    %e2 = index inbounds u8 %out, 8
    store u32 77, %e2
    %e3 = index inbounds u8 %out, 12
    store u32 55, %e3
    %e4 = index inbounds u8 %out, 16
    store u32 33, %e4
    return void
  block ^ok:
    store u32 1, %out
    %a = index inbounds u8 %out, 4
    store u32 %x, %a
    %b = index inbounds u8 %out, 60
    store u32 10, %b
    %c = index inbounds u8 %out, 76
    store u32 42, %c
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

function @check_env(%x : u32, %cost : u32) -> u32 [no_inline=yes] {
  slot $out : obj<80x4>
  block ^entry:
    %p = addr $out
    call void @forward_env(%p, %x, %cost)
    %tag = load u32 %p
    %is_err = cmp eq u32 %tag, 2
    branch %is_err, ^err, ^ok
  block ^err:
    %e1p = index inbounds u8 %p, 4
    %e1 = load u32 %e1p
    %e4p = index inbounds u8 %p, 16
    %e4 = load u32 %e4p
    %sum = binary add u32 %e1, %e4
    return u32 %sum
  block ^ok:
    %ap = index inbounds u8 %p, 4
    %a = load u32 %ap
    %bp = index inbounds u8 %p, 60
    %b = load u32 %bp
    %cp = index inbounds u8 %p, 76
    %c = load u32 %cp
    %s1 = binary add u32 %a, %b
    %s2 = binary add u32 %s1, %c
    return u32 %s2
}

function @fixed_descend(%depth : i32) -> i32 [no_inline=yes] {
  slot $pad : obj<4096x4>
  block ^entry:
    %p = addr $pad
    store volatile i32 %depth, %p
    %done = cmp eq i32 %depth, 0
    branch %done, ^base, ^step
  block ^base:
    %v = load volatile i32 %p
    return i32 %v
  block ^step:
    %next = binary sub i32 %depth, 1
    %sub = call i32 @fixed_descend(%next)
    %here = load volatile i32 %p
    %sum = binary add i32 %sub, %here
    return i32 %sum
}
