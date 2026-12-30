// Conversions between vectors and numbers, comparisons with their kind in the
// name, lanes and halves of vectors, and string instructions that spell out
// their operands. A suffix tells the width of an integer in memory.
typedef float Floats __attribute__((vector_size(16)));
typedef double Doubles __attribute__((vector_size(16)));

extern "C" double from_wide(const long* value) {
    double output;
    asm("cvtsi2sdq %1, %0" : "=x"(output) : "m"(*value));
    return output;
}
extern "C" double from_narrow(const int* value) {
    double output;
    asm("cvtsi2sdl %1, %0" : "=x"(output) : "m"(*value));
    return output;
}
extern "C" long truncated(double value) {
    long output;
    asm("cvttsd2siq %1, %0" : "=r"(output) : "x"(value));
    return output;
}
extern "C" int rounded(const float* value) {
    int output;
    asm("cvtss2si %1, %0" : "=r"(output) : "m"(*value));
    return output;
}
// Without an order, all three flags are set.
extern "C" int order(double left, const double* right) {
    bool below, equal, unordered;
    asm("ucomisd %3, %4" : "=@ccb"(below), "=@cce"(equal), "=@ccp"(unordered)
        : "m"(*right), "x"(left));
    return below + 2 * equal + 4 * unordered;
}
extern "C" int less(Floats left, Floats right) {
    int mask;
    asm("cmpltps %2, %1; movmskps %1, %0" : "=r"(mask), "+x"(left) : "x"(right));
    return mask;
}
extern "C" int not_less(Floats left, const Floats* right) {
    int mask;
    asm("cmpps $5, %2, %1; movmskps %1, %0" : "=r"(mask), "+x"(left) : "m"(*right));
    return mask;
}
extern "C" float sum(Floats value) {
    Floats half;
    asm("movhlps %1, %0; addps %1, %0; movaps %0, %1; shufps $0x55, %1, %1; addss %1, %0"
        : "=&x"(half), "+x"(value));
    return half[0];
}
extern "C" Doubles halves(const double* low, const double* high) {
    Doubles output;
    asm("movlpd %1, %0; movhpd %2, %0" : "=&x"(output) : "m"(*low), "m"(*high));
    return output;
}
extern "C" int lanes(Floats value, int lane) {
    asm("pinsrw $6, %1, %0; pextrw $1, %0, %1" : "+x"(value), "+r"(lane));
    int inserted;
    asm("pextrw $6, %1, %0" : "=r"(inserted) : "x"(value));
    return inserted * 65536 + lane;
}

extern "C" long position(const char* text, long length, char byte) {
    long rest = length;
    asm("repne scasb %%es:(%0), %2" : "+D"(text), "+c"(rest) : "a"(byte) : "cc", "memory");
    return length - rest - 1;
}
extern "C" int same(const char* left, const char* right, long length) {
    bool equal;
    asm("repe cmpsb %%es:(%1), (%0)" : "+S"(left), "+D"(right), "+c"(length), "=@cce"(equal)
        : : "memory");
    return equal;
}
extern "C" int second(const short* values) {
    int output = 0;
    asm("lodsw (%0), %w1; lodsw %%ds:(%0), %w1" : "+S"(values), "+a"(output) : : "memory");
    return output;
}
