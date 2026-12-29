struct Halves { unsigned long high, low; };

// Both halves come back in the register that the division wants for the other
// one, and the divisor belongs in r10.
extern "C" __attribute__((noinline)) Halves make_halves(unsigned long high, unsigned long low) {
    Halves both = {high, low};
    return both;
}

extern "C" unsigned long divide_halves(unsigned long high, unsigned long low, const unsigned long* divisor) {
    Halves both = make_halves(high, low);
    register unsigned long by asm("r10") = *divisor;
    unsigned long quotient, remainder;
    asm ("divq %4" : "=a" (quotient), "=d" (remainder) : "a" (both.low), "d" (both.high), "r" (by));
    return quotient - remainder;
}

// The arguments are in rdi and rsi.
extern "C" unsigned long exchanged_arguments(unsigned long first, unsigned long second, unsigned long third) {
    register unsigned long other asm("r10") = third;
    unsigned long result;
    asm ("leaq (%1, %2, 2), %0; leaq (%0, %3, 4), %0" : "=&a" (result) : "D" (second), "S" (first), "r" (other));
    return result;
}
