// Calls a function on another stack. The word above the new frame holds the
// old stack pointer, so only an expression can find the caller's frame.
.intel_syntax noprefix
.text
.globl call_on_stack
.type call_on_stack, @function
call_on_stack:
    .cfi_startproc simple
    .cfi_def_cfa rsp, 8
    .cfi_offset rip, -8
    mov -8[rdx], rsp
    lea rsp, -16[rdx]
    .cfi_escape 0x0f, /* DW_CFA_def_cfa_expression */ 2 + 1 + 2, 0x70 + 7, 8, /* DW_OP_breg7: rsp + 8 */ 0x06, /* DW_OP_deref */ 0x23, 4 * 2 // DW_OP_plus_uconst
    mov rax, rdi
    mov rdi, rsi
    call rax                    // may throw
    mov rsp, 8[rsp]
    .cfi_def_cfa rsp, 8
    ret
    .cfi_endproc
.section .note.GNU-stack,"",@progbits
