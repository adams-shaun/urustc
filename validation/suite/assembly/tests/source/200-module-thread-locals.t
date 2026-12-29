// The four ways to reach a thread's variable, each with the relocations of
// its name, and the sections that hold such variables.
    .text
    .globl general_dynamic
    .type general_dynamic, @function
general_dynamic:
    pushq %rbx
    .byte 0x66
    leaq counter@tlsgd(%rip), %rdi
    .byte 0x66, 0x66, 0x48
    call __tls_get_addr@PLT
    popq %rbx
    ret
    .globl local_dynamic
    .type local_dynamic, @function
local_dynamic:
    pushq %rbx
    leaq hidden_pair@tlsld(%rip), %rdi
    call __tls_get_addr@PLT
    movl hidden_pair@dtpoff+4(%rax), %eax
    popq %rbx
    ret
    .globl initial_exec
    .type initial_exec, @function
initial_exec:
    movq counter@gottpoff(%rip), %rax
    addq %fs:0, %rax
    ret
    .globl local_exec
    .type local_exec, @function
local_exec:
    movq %fs:0, %rax
    leaq counter@tpoff(%rax), %rax
    ret
    .globl sums
    .type sums, @function
sums:
    movl %fs:counter@tpoff, %eax
    movq $hidden_pair@tpoff, %rdx
    addl %fs:4(%rdx), %eax
    movabsq $zeroed@tpoff, %rdx
    addl %fs:(%rdx), %eax
    movl $5, %fs:zeroed@tpoff
    ret

    .section .tdata,"awT",@progbits
    .balign 4
    .globl counter
    .type counter, @tls_object
counter:
    .long 100
    .size counter, 4
hidden_pair:
    .long 20, 30
    .section .tbss,"awT",@nobits
    .balign 4
zeroed:
    .zero 4
    .section .note.GNU-stack,"",@progbits
