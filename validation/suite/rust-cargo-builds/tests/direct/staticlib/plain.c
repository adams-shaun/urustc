#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

uint16_t plain_largest(const uint16_t *numbers, size_t count);

_Noreturn void plain_failed(uint32_t line) {
    printf("panicked at line %u\n", line);
    exit(3);
}

/* rustc's `core` is compiled to unwind, which names this function. No panic
   gets that far here. */
void rust_eh_personality(void) {}

int main(void) {
    const uint16_t numbers[] = {7, 900, 41};
    printf("%u\n", plain_largest(numbers, 3));
    return plain_largest(numbers, 0);
}
