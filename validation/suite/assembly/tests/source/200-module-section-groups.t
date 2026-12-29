// Section groups: a linker keeps one group of each signature from all
// objects, and drops the others whole. The driver defines the same group.
#define SHARED_GROUP(value)                                                   \
    asm(".pushsection shared_items, \"aG\", @progbits, item_group, comdat\n"  \
        ".weak shared_item\n"                                                 \
        ".hidden shared_item\n"                                               \
        "shared_item: .long " #value "\n"                                     \
        ".popsection\n"                                                       \
        ".pushsection shared_names, \"aG\", \"progbits\", item_group, comdat\n" \
        ".asciz \"item\"\n"                                                   \
        ".popsection\n")

#ifndef DRIVER
SHARED_GROUP(7);

// This group is not shared with other objects.
asm(".pushsection own_items, \"aG\", @progbits, own_group\n"
    ".long 1\n"
    ".popsection\n"
    ".pushsection own_items, \"aG\", @progbits, own_group\n"
    ".long 2\n"
    ".popsection\n"
    // Outside of the group, this is another section with the same name.
    ".pushsection own_items, \"a\", @progbits\n"
    ".long 3\n"
    ".popsection\n");

// Nothing refers to this section, but it tells linkers to keep it.
asm(".pushsection kept_items, \"aR\", \"progbits\"\n"
    ".long 4\n"
    ".popsection\n");

extern "C" int started;
int started = 0;
asm(".text\n"
    "start_it:\n"
    "    addl $5, started(%rip)\n"
    "    ret\n"
    ".section .init_array, \"aw\"\n"
    "    .balign 8\n"
    "    .quad start_it\n"
    ".section .init_array.200, \"aw\", \"init_array\"\n"
    "    .quad start_it\n"
    ".text\n");

extern "C" int shared_item;
extern "C" int first_item() { return shared_item; }
#endif
