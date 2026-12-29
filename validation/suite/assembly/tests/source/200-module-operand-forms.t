// Operands that select another encoding: a 64-bit address of the
// accumulator, a `nop` of any length, a far pointer, and branches whose
// distance has one byte.
.intel_syntax noprefix
.text
.globl wide_address
.type wide_address, @function
wide_address:
    movabs eax, cell
    movabs cell + 4, eax
    movabs rax, qword ptr [cell]
    shr rax, 32
    movabs al, byte ptr [bytes + 1]
    ret

.globl far_call
.type far_call, @function
far_call:
    sub rsp, 24
    mov dword ptr [rsp], offset far_target
    mov word ptr [rsp + 4], cs
    call fword ptr [rsp]
    add rsp, 24
    ret
far_target:
    mov eax, 33
    retf

.globl count
.type count, @function
count:
    mov rcx, rdi
    xor eax, eax
    jrcxz 2f
1:  add eax, 3
    nop word ptr cs:[rax + rax + 512]
    loop 1b
2:  rep ret

.globl lengths
.type lengths, @function
lengths:
    mov eax, dword ptr sizes[rip]
    ret

// These are not executed. Their lengths tell the encodings apart.
11: nop eax
12: nop word ptr [rax]
13: xbegin 2b
14: xabort 5
15: xend
16: retf 8
17: data16 data16 rex64 call count
18: jecxz 18b
19: xchg ax, ax
20:

.section .rodata
sizes:
    .byte 12b - 11b, 13b - 12b, 14b - 13b, 15b - 14b
bytes:
    .byte 1, 16
.globl more_sizes
more_sizes:
    .byte 16b - 15b, 17b - 16b, 18b - 17b, 19b - 18b, 20b - 19b
.data
    .balign 8
cell:
    .long 0x1234, 0
.section .note.GNU-stack,"",@progbits
