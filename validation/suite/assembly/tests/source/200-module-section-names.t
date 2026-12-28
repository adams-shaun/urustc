// The name of a section is a string, or everything up to a space or a comma.
.section "{\"key\": \"a, b\"}","a",@progbits
.globl quoted_name
quoted_name:
    .byte 1
.pushsection a=b$c-d:{e}/f+%g,"a",@progbits
.globl odd_name
odd_name:
    .byte 2
.pushsection -9 , "aw" , @progbits
.globl written_name
written_name:
    .byte 3
.popsection
    .byte 4
.popsection
    .byte 5
.section .note.GNU-stack,"",@progbits
