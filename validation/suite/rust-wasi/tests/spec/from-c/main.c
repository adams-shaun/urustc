#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

uint32_t word_seen(const char *word);
int word_each(int (*show)(const uint8_t *word, size_t length, uint32_t times));
uint32_t word_arguments(void);

static int show(const uint8_t *word, size_t length, uint32_t times) {
    return printf("%.*s %u\n", (int)length, (const char *)word, times);
}

int main(int argc, char **argv) {
    for (int at = 1; at < argc; at++) word_seen(argv[at]);
    printf("%u\n", word_seen("sea"));
    printf("%d characters\n", word_each(show));
    fflush(stdout);
    return word_arguments() != (uint32_t)argc;
}
