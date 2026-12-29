// A jump within the template has the shortest distance that reaches its
// label. One jump that grows can move the label of another out of reach.
#define LENGTH(jump, gap)                                                     \
    ({                                                                        \
        long begin, end;                                                      \
        asm("lea 1f(%%rip), %0\n\t"                                           \
            "lea 2f(%%rip), %1\n\t"                                           \
            "xor %%ecx, %%ecx\n"                                              \
            "1: " jump " 3f\n"                                                \
            "2: .skip " #gap ", 0x90\n"                                       \
            "3:"                                                              \
            : "=r"(begin), "=r"(end) : : "rcx", "cc");                        \
        end - begin;                                                          \
    })

extern "C" int lengths()
{
    if (LENGTH("jmp", 127) != 2 || LENGTH("jmp", 128) != 5)
        return 1;
    if (LENGTH("je", 127) != 2 || LENGTH("je", 128) != 6)
        return 2;
    return LENGTH("call 4f; 4: pop %%rcx; jmp", 0) != 8;
}

// The second jump is long, so the first one does not reach either.
extern "C" long chained(int value)
{
    long begin, end;
    asm("lea 1f(%%rip), %0\n\t"
        "lea 2f(%%rip), %1\n\t"
        "test %2, %2\n"
        "1: jne 3f\n"
        "2: .skip 123, 0x90\n\t"
        "jmp 4f\n"
        "3: .skip 128, 0x90\n"
        "4:"
        : "=&r"(begin), "=&r"(end) : "r"(value) : "cc");
    return end - begin;
}

extern "C" int backwards(int count)
{
    int sum = 0;
    asm("1: add %1, %0\n\t"
        ".balign 16\n\t"
        "sub $1, %1\n\t"
        "jg 1b\n\t"
        ".skip 128, 0x90"
        : "+r"(sum), "+r"(count) : : "cc");
    return sum;
}
