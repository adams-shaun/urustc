// `.ifdef` in a template sees the names that the file defines before it, in
// other templates as well. Copies of one template thus share its data.
#define COUNTED(result)                                                       \
    asm(".ifndef shared_count\n\t"                                            \
        ".pushsection .data\n\t"                                              \
        ".balign 4\n"                                                         \
        "shared_count: .long 100\n\t"                                         \
        ".popsection\n\t"                                                     \
        ".endif\n\t"                                                          \
        "mov $1, %0\n\t"                                                      \
        "lock xaddl %0, shared_count(%%rip)"                                  \
        : "=&r"(result) : : "cc", "memory")

extern "C" int first()
{
    int result;
    COUNTED(result);
    return result;
}

extern "C" int second()
{
    int one, two;
    COUNTED(one);
    COUNTED(two);
    return one * 1000 + two;
}

// Each probe has a counter of its own, and they share a total. The conditions
// of one template thus have different answers.
#define PROBE(name)                                                           \
    asm(".ifndef " name "_hits\n\t"                                           \
        ".local " name "_hits\n\t"                                           \
        ".comm " name "_hits, 4, 4\n\t"                                      \
        ".endif\n\t"                                                         \
        "incl " name "_hits(%%rip)\n\t"                                      \
        ".ifndef total_hits\n\t"                                             \
        ".pushsection .bss\n\t"                                              \
        ".globl total_hits\n\t"                                              \
        ".balign 4\n"                                                        \
        "total_hits: .zero 4\n\t"                                            \
        ".popsection\n\t"                                                    \
        ".endif\n\t"                                                         \
        "incl total_hits(%%rip)" : : : "cc", "memory")

extern "C" void probes()
{
    PROBE("one");
    PROBE("two");
    PROBE("one");
}

extern "C" int hits_of_one()
{
    int result;
    asm("mov one_hits(%%rip), %0" : "=r"(result));
    return result;
}

asm("file_label: .byte 0xc3");

extern "C" int own_names()
{
    int result = 0;
    asm("1:\n"
        "own_name:\n\t"
        ".set own_alias, own_name\n\t"
        ".ifdef own_name\n\t"
        "or $1, %0\n\t"
        ".endif\n\t"
        ".ifdef own_alias\n\t"
        "or $2, %0\n\t"
        ".endif\n\t"
        ".ifdef file_label\n\t"
        "or $4, %0\n\t"
        ".endif\n\t"
        ".ifdef nowhere_defined\n\t"
        "or $8, %0\n\t"
        ".endif"
        : "+r"(result) : : "cc");
    return result;
}
