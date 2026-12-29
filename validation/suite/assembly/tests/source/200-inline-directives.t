// A template may use the directives of a file: names for numbers, sections,
// and data that holds addresses, distances and other formats.
extern "C" int table[4];
int table[4] = {3, 5, 7, 11};

extern "C" int names()
{
    int result;
    asm(".set WIDTH, 4\n\t"
        "INDEX = 2\n\t"
        ".equiv LAST, INDEX + 1\n\t"
        "lea table(%%rip), %%rdx\n\t"
        "mov INDEX * WIDTH(%%rdx), %0\n\t"
        "add LAST * WIDTH(%%rdx), %0\n\t"
        ".set WIDTH, 100\n\t"
        "add $WIDTH, %0"
        : "=r"(result) : : "rdx", "cc");
    return result;
}

// Another name of a symbol, which this object may not define.
extern "C" int second()
{
    int result;
    asm(".set second_entry, table + 4\n\t"
        "mov second_entry(%%rip), %0"
        : "=r"(result));
    return result;
}

extern "C" int dispatch(int choice)
{
    int result;
    asm("lea 1f(%%rip), %%rdx\n\t"
        "movslq (%%rdx, %1, 4), %%rcx\n\t"
        "add %%rdx, %%rcx\n\t"
        "jmp *%%rcx\n"
        "1: .long 2f - 1b, 3f - 1b, 4f - 1b\n"
        "2: mov $10, %0\n\t"
        "jmp 5f\n"
        "3: mov $20, %0\n\t"
        "jmp 5f\n"
        "4: mov $30, %0\n"
        "5:"
        : "=&r"(result) : "r"((long)choice) : "rcx", "rdx", "cc");
    return result;
}

extern "C" const unsigned char *formats()
{
    const unsigned char *result;
    asm("lea 1f(%%rip), %0\n\t"
        "jmp 5f\n"
        "1: .uleb128 5, 300, 3f - 2f\n\t"
        ".sleb128 -300, 63, 64, 2f - 3f\n\t"
        ".float 1.5\n\t"
        ".double -2.5e3\n"
        "2: .skip 200\n"
        "3: .fill 2, 2, 0x1234\n"
        "5:"
        : "=r"(result));
    return result;
}

extern "C" long *own_storage()
{
    long *result;
    asm(".local private_storage\n\t"
        ".comm private_storage, 16, 16\n\t"
        ".lcomm private_count, 4\n\t"
        "addl $1, private_count(%%rip)\n\t"
        ".comm shared_storage, 8, 8\n\t"
        "lea private_storage(%%rip), %0\n\t"
        "addq $1, 8(%0)\n\t"
        "addq $2, shared_storage(%%rip)"
        : "=r"(result) : : "cc", "memory");
    return result;
}
