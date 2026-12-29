// Places at a distance from a label of the template, or from the start of
// the instruction itself.
extern "C" long label_distance()
{
    long far, near;
    asm("lea 1f+4(%%rip), %0\n\t"
        "lea 1f(%%rip), %1\n"
        "1:"
        : "=r"(far), "=r"(near));
    return far - near;
}

extern "C" long own_distance()
{
    long own, label;
    asm("1: lea .(%%rip), %0\n\t"
        "lea 1b(%%rip), %1"
        : "=r"(own), "=r"(label));
    return own - label;
}

extern "C" int skipped_code(int value)
{
    asm("jmp 1f+2\n"
        "1: ud2\n\t"
        "add $1, %0\n\t"
        "test %0, %0\n\t"
        "jne 2f + 2\n"
        "2: ud2\n\t"
        "add $1, %0"
        : "+r"(value) : : "cc");
    return value;
}
