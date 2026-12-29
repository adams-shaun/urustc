#include <cstdio>

extern "C" unsigned long divide_halves(unsigned long, unsigned long, const unsigned long*);
extern "C" unsigned long exchanged_arguments(unsigned long, unsigned long, unsigned long);

int main() {
    const unsigned long divisor = 100;
    // 3 * 2^64 + 4 is 553402322211286548 * 100 + 52.
    if (divide_halves(3, 4, &divisor) != 553402322211286548ul - 52) return 1;
    if (exchanged_arguments(1, 10, 1000) != 10 + 2 * 1 + 4 * 1000) return 2;
    std::puts("inputs that change places leave the input of r10 alone");
}
