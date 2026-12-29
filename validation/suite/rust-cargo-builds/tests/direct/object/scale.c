#include <stdint.h>
#include <stdio.h>

uint32_t scale(uint32_t value, uint32_t by);

int main(void) {
    printf("%u\n", scale(7, 3));
    return 0;
}
