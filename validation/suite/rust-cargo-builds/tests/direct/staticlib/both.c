#include <stdint.h>
#include <stdio.h>

uint32_t left(uint32_t n), right(uint32_t n);
uint32_t left_calls(void), right_calls(void);

int main(void) {
    printf("%u %u\n", left(1), right(1));
    printf("%u %u\n", left_calls(), right_calls());
    return 0;
}
