#define DRIVER
#include "200-module-section-groups.t"

SHARED_GROUP(7);
asm(".pushsection own_items, \"aG\", @progbits, own_group\n"
    ".long 4\n"
    ".popsection\n");

extern "C" {
int first_item();
extern int started;
extern const int __start_shared_items[], __stop_shared_items[];
extern const char __start_shared_names[], __stop_shared_names[];
extern const int __start_own_items[], __stop_own_items[];
extern const int __start_kept_items[], __stop_kept_items[];
}

int main()
{
    if (first_item() != 7 || started != 10)
        return 1;
    if (__stop_shared_items - __start_shared_items != 1)
        return 2;
    if (__stop_shared_names - __start_shared_names != 5)
        return 3;
    int sum = 0;
    for (const int *item = __start_own_items; item != __stop_own_items; ++item)
        sum += *item;
    if (__stop_own_items - __start_own_items != 4 || sum != 10)
        return 4;
    return __stop_kept_items - __start_kept_items != 1;
}
