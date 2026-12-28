// A call or jump through the global offset table reads the slot of its target.
.text
.globl call_attached
.type call_attached, @function
call_attached:
    sub $8, %rsp
    call *table_target@GOTPCREL(%rip)
    add $8, %rsp
    add $1, %rax
    ret
.globl jump_attached
.type jump_attached, @function
jump_attached:
    jmp *table_target@GOTPCREL(%rip)
.intel_syntax noprefix
.globl call_written
.type call_written, @function
call_written:
    sub rsp, 8
    call [rip + table_target@GOTPCREL]
    add rsp, 8
    add rax, 2
    ret
.globl jump_written
.type jump_written, @function
jump_written:
    jmp qword ptr [rip + table_target@GOTPCREL]
.att_syntax
.section .note.GNU-stack,"",@progbits
