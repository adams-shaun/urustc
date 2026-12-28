#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

extern const uint32_t SHELF_VERSION;
size_t shelf_label(const char *text);
int32_t shelf_at(const int32_t *numbers, size_t count, size_t at);
uint64_t shelf_sum(uint32_t count);
uint32_t tally_calls(void);

int main(void) {
    const int32_t numbers[] = {4, 5, 6};
    size_t length = shelf_label("from c");
    int32_t inside = shelf_at(numbers, 3, 2), outside = shelf_at(numbers, 3, 3);
    printf("%zu %d %d %llu\n", length, inside, outside, (unsigned long long)shelf_sum(100));
    printf("version %u, %u calls\n", SHELF_VERSION, tally_calls());
    return 0;
}
