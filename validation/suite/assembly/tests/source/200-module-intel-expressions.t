// Numbers of an Intel operand: a shift binds less closely than a sum, and
// the operators also have names. A field after the brackets adds to them.
.intel_syntax noprefix
.text
.globl numbers
.type numbers, @function
numbers:
    mov dword ptr [rdi], 1 + 2 << 3
    mov dword ptr [rdi].4, 6 & 3 + 1
    mov dword ptr 4[rdi].4, -8 >> 1
    mov dword ptr [rdi + 12], not 5 and 7 or 8
    mov dword ptr [rdi + 16], 17 mod 5 shl 2
    mov dword ptr [rdi + 24] - 4, 0x10 - 4 * 2 xor 1
    mov dword ptr [rdi][24], ((1 | 2) + 1) * (2 + 3)
    ret

// `offset` takes an address in an address too, and parentheses group.
.globl addresses
.type addresses, @function
addresses:
    mov rax, [offset table + rdi * 8]
    lea rcx, [rip + table]
    add rax, [rcx + (rdi * 8 + 8)]
    push 100
    xor ecx, ecx
    add rax, [rcx + rsp]
    pop rcx
    ret

// A 32-bit field holds the address, except in `movabs`.
.globl widths
.type widths, @function
widths:
5:  mov rax, offset table + 8
6:  movabs rcx, offset table + 8
7:  cmp rax, rcx
    jne short 4f
    movzx eax, byte ptr lengths[rip]
    imul eax, eax, 100
    movzx ecx, byte ptr lengths[rip + 1]
    add eax, ecx
4:  ret

// A branch or an address may lie at a distance from its label.
.globl distances
.type distances, @function
distances:
    jmp 1f + 2
1:  ud2
    lea rax, [rip + 2f + 2]
    call rax
    call skipped + 2
    jne skipped + 6
2:  ud2
    mov ecx, 20
    ret
.type skipped, @function
skipped:
    ud2
    add ecx, 1
    ret
    mov eax, ecx
    ret

.section .rodata
lengths:
    .byte 6b - 5b, 7b - 6b
    .balign 8
table:
    .quad 1, 20, 300
.section .note.GNU-stack,"",@progbits
