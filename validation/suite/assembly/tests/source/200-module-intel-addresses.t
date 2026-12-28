// The displacement of an Intel address may stand before the brackets, and
// more than one pair may follow. All their terms add up.
.intel_syntax noprefix
.text
.globl before_brackets
.type before_brackets, @function
before_brackets:
    mov rax, 8[rdi]             // values[1]
    mov rcx, -0x8[rdi + 24]     # values[2]
    imul rax, rax, 10
    add rax, rcx                /* the terms of both sides */
    imul rax, rax, 10
    add rax, qword ptr 8 * 3[rdi]
    ret
.globl two_brackets
.type two_brackets, @function
two_brackets:
    mov rax, [rdi][rsi * 8]
    imul rax, rax, 10
    add rax, 8[rdi][rsi * 8]
    imul rax, rax, 10
    add rax, qword ptr -8[rdi + 16][rsi * 8 + 8]
    ret

// A symbol without brackets names the memory at its address.
.globl symbols
.type symbols, @function
symbols:
    mov eax, second[rip]
    imul eax, eax, 10
    add eax, dword ptr first + 4[rip]
    imul eax, eax, 10
    add eax, first
    imul eax, eax, 10
    add eax, first[rdi * 4]
    mov ecx, offset first + 8
    cmp rcx, offset second
    sete cl
    movzx ecx, cl
    imul eax, eax, 10
    add eax, ecx
    ret

.globl stores
.type stores, @function
stores:
    mov dword ptr -4[rsp], 5
    inc dword ptr -4[rsp]
    mov eax, -4[rsp]
    mov written[rip], eax
    lock add dword ptr written, 1
    mov eax, written
    ret

.globl indirect
.type indirect, @function
indirect:
    lea rdx, table[rip]
    jmp 8[rdx + rdi * 8]
1:
    mov eax, 11
    ret
2:
    call qword ptr returning[rip]
    add eax, 1
    ret
3:
    mov eax, 21
    ret

// Behind a segment, a number is an address too.
.globl thread_pointer
.type thread_pointer, @function
thread_pointer:
    mov rax, qword ptr fs:0
    cmp rax, fs:[0]
    sete cl
    mov rdx, rax
    neg rdx
    cmp rax, fs:0[rdx][rax]
    sete al
    and al, cl
    movzx eax, al
    ret

.section .rodata
    .balign 8
table:
    .quad 0, 1b, 2b
returning:
    .quad 3b
first:
    .long 1, 2
second:
    .long 3
.data
written:
    .long 0
.section .note.GNU-stack,"",@progbits
